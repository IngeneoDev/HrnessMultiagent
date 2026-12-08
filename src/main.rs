use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use clap::{Parser, Subcommand, ValueEnum};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{env, fs, path::PathBuf, time::Duration};
use uuid::Uuid;

#[derive(Parser)]
#[command(name="harness", version, about="Harness multiagente local — prototipo experimental")]
struct Cli { #[command(subcommand)] command: Command }
#[derive(Subcommand)]
enum Command {
    /// Envía un prompt al backend Gemini API o Amazon Ergo en Bedrock.
    Ask { #[arg(long, value_enum, default_value_t=Provider::Gemini)] provider: Provider, #[arg(required=true)] prompt: Vec<String> },

    /// Muestra las últimas ejecuciones almacenadas localmente.
    History { #[arg(long, default_value_t=20)] limit: u32 },
    /// Comprueba configuración local sin enviar datos ni llamar a un modelo.
    Doctor,
}
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Provider { Gemini, Ergo }
#[derive(Serialize, Deserialize)]
struct Event<'a> { id: String, at: String, kind: &'a str, model: &'a str, prompt: &'a str, response: Option<String>, input_tokens: Option<u64>, output_tokens: Option<u64>, usage_source: &'a str, status: &'a str }

fn db_path() -> Result<PathBuf> {
    let root = if cfg!(target_os="windows") { env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or(env::current_dir()?) } else { env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or(env::var_os("HOME").map(PathBuf::from).unwrap_or(env::current_dir()? ).join(".local/share")) };
    let dir = root.join("harness-multiagente"); fs::create_dir_all(&dir)?; Ok(dir.join("events.sqlite3"))
}
fn open_db() -> Result<Connection> {
    let conn=Connection::open(db_path()?)?;
    conn.pragma_update(None,"journal_mode","WAL")?;
    conn.execute_batch("CREATE TABLE IF NOT EXISTS events(id TEXT PRIMARY KEY, at TEXT NOT NULL, kind TEXT NOT NULL, model TEXT NOT NULL, prompt TEXT NOT NULL, response TEXT, input_tokens INTEGER, output_tokens INTEGER, usage_source TEXT NOT NULL, status TEXT NOT NULL);")?; Ok(conn)
}
fn save(e:&Event<'_>) -> Result<()> { let c=open_db()?; c.execute("INSERT INTO events VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",params![e.id,e.at,e.kind,e.model,e.prompt,e.response,e.input_tokens,e.output_tokens,e.usage_source,e.status])?; Ok(()) }

fn parse_response(body: &Value) -> Result<(String, Option<u64>, Option<u64>)> {
    let text=body["candidates"][0]["content"]["parts"].as_array().map(|ps| ps.iter().filter_map(|p|p["text"].as_str()).collect::<Vec<_>>().join("\n")).filter(|s|!s.is_empty()).ok_or_else(||anyhow!("Gemini devolvió respuesta sin texto: {}",body))?;
    let input=body["usageMetadata"]["promptTokenCount"].as_u64();
    let output=body["usageMetadata"]["candidatesTokenCount"].as_u64();
    Ok((text,input,output))
}

async fn gemini(prompt: &str, model: &str, key: &str) -> Result<(String,Option<u64>,Option<u64>)> {
    let url=format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let client=reqwest::Client::builder().timeout(Duration::from_secs(90)).build()?;
    let mut last=None;
    for attempt in 0..3 {
        let r=client.post(&url).header("x-goog-api-key",key).json(&json!({"contents":[{"role":"user","parts":[{"text":prompt}]}]})).send().await?;
        let status=r.status(); let body:Value=r.json().await.unwrap_or(Value::Null);
        if status.is_success() {
            return parse_response(&body);
        }
        let msg=body["error"]["message"].as_str().unwrap_or("error sin detalle").to_string();
        if !(status.as_u16()==429 || status.is_server_error() || status.as_u16()==408) { return Err(anyhow!("Gemini API HTTP {}: {}",status,msg)); }
        last=Some(anyhow!("Gemini API HTTP {}: {}",status,msg));
        if attempt<2 { tokio::time::sleep(Duration::from_millis(600u64*(1u64<<attempt))).await; }
    }
    Err(last.unwrap_or_else(||anyhow!("fallo transitorio")))
}

async fn amazon_ergo(prompt: &str, model: &str, region: &str, token: &str) -> Result<(String,Option<u64>,Option<u64>)> {
    let url=format!("https://bedrock-runtime.{region}.amazonaws.com/openai/v1/chat/completions");
    let client=reqwest::Client::builder().timeout(Duration::from_secs(180)).build()?;
    let response=client.post(&url).bearer_auth(token).json(&json!({
        "model":model,
        "messages":[{"role":"user","content":prompt}],
        "max_tokens":8192
    })).send().await.context("No se pudo conectar a Amazon Bedrock")?;
    let status=response.status(); let body:Value=response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let msg=body["error"]["message"].as_str().or_else(||body["message"].as_str()).unwrap_or("error sin detalle");
        return Err(anyhow!("Amazon Bedrock HTTP {}: {}",status,msg));
    }
    let text=body["choices"][0]["message"]["content"].as_str().map(str::to_owned).filter(|s|!s.is_empty()).ok_or_else(||anyhow!("Amazon Ergo devolvió respuesta sin texto: {}",body))?;
    let input=body["usage"]["prompt_tokens"].as_u64(); let output=body["usage"]["completion_tokens"].as_u64();
    Ok((text,input,output))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli=Cli::parse();
    match cli.command {
        Command::Doctor => {
            println!("Harness MVP · Rust {}",env!("CARGO_PKG_VERSION")); println!("DB: {}",db_path()?.display());
            println!("GEMINI_API_KEY: {}",if env::var("GEMINI_API_KEY").is_ok(){"configurada (no se muestra)"}else{"no configurada"});
            println!("AWS_BEARER_TOKEN_BEDROCK: {}",if env::var("AWS_BEARER_TOKEN_BEDROCK").is_ok(){"configurada (no se muestra)"}else{"no configurada"});
            println!("Gemini: {}",env::var("GEMINI_MODEL").unwrap_or_else(|_|"gemini-4-hydrogen".into()));
            println!("Ergo: {} en {}",env::var("ERGO_MODEL").unwrap_or_else(|_|"global.amazon.ergo-1.0".into()),env::var("AWS_REGION").unwrap_or_else(|_|"us-west-2".into()));
        }
        Command::Ask{provider,prompt} => {
            let text=prompt.join(" ");
            let (model,result)=match provider {
                Provider::Gemini => { let m=env::var("GEMINI_MODEL").unwrap_or_else(|_|"gemini-4-hydrogen".into()); let k=env::var("GEMINI_API_KEY").context("Falta GEMINI_API_KEY. Configúrala en el entorno; no la compartas ni la pongas en el repositorio.")?; let r=gemini(&text,&m,&k).await; (m,r) }
                Provider::Ergo => { let m=env::var("ERGO_MODEL").unwrap_or_else(|_|"global.amazon.ergo-1.0".into()); let region=env::var("AWS_REGION").unwrap_or_else(|_|"us-west-2".into()); let token=env::var("AWS_BEARER_TOKEN_BEDROCK").context("Falta AWS_BEARER_TOKEN_BEDROCK. Configura una clave/API token de Amazon Bedrock en el entorno; nunca la guardes en Git.")?; let r=amazon_ergo(&text,&m,&region,&token).await; (m,r) }
            };
            let run=Uuid::new_v4().to_string();
            match result {
                Ok((answer,input,output)) => { let e=Event{id:run,at:Utc::now().to_rfc3339(),kind:"model_call",model:&model,prompt:&text,response:Some(answer.clone()),input_tokens:input,output_tokens:output,usage_source:if input.is_some()||output.is_some(){"provider_reported"}else{"unavailable"},status:"completed"}; save(&e)?; println!("{answer}\n\n---\nmodelo={model} · tokens entrada={:?} salida={:?} · run={}",input,output,e.id); }
                Err(err) => { let e=Event{id:run,at:Utc::now().to_rfc3339(),kind:"model_call",model:&model,prompt:&text,response:None,input_tokens:None,output_tokens:None,usage_source:"unavailable",status:"failed"}; save(&e)?; eprintln!("Llamada fallida; estado registrado: {err}"); std::process::exit(1); }
            }
        }
        Command::History{limit} => { let c=open_db()?; let mut s=c.prepare("SELECT at,model,status,input_tokens,output_tokens,substr(prompt,1,90) FROM events ORDER BY at DESC LIMIT ?1")?; let rows=s.query_map([limit],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,Option<u64>>(3)?,r.get::<_,Option<u64>>(4)?,r.get::<_,String>(5)?)))?; for row in rows { let (at,m,st,i,o,p)=row?; println!("{at} | {m} | {st} | in={i:?} out={o:?} | {p}"); } }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_text_and_provider_usage() {
        let body=json!({"candidates":[{"content":{"parts":[{"text":"hola"},{"text":"mundo"}]}}],"usageMetadata":{"promptTokenCount":17,"candidatesTokenCount":9}});
        let (text,input,output)=parse_response(&body).unwrap();
        assert_eq!(text,"hola\nmundo"); assert_eq!(input,Some(17)); assert_eq!(output,Some(9));
    }
    #[test]
    fn missing_usage_is_not_fabricated() {
        let body=json!({"candidates":[{"content":{"parts":[{"text":"ok"}]}}]});
        let (_,input,output)=parse_response(&body).unwrap();
        assert_eq!(input,None); assert_eq!(output,None);
    }
    #[test]
    fn malformed_response_fails_validation() {
        assert!(parse_response(&json!({"candidates":[]})).is_err());
    }
}
