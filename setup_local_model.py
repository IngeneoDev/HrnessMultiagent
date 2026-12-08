#!/usr/bin/env python3
"""Download Qwen3-0.6B Q4_K_M locally with SHA-256 verification."""
import hashlib,sys,urllib.request
from pathlib import Path
import os
HOME=Path.home();base=Path(os.environ.get('LOCALAPPDATA') or os.environ.get('XDG_DATA_HOME',HOME/'.local/share'))/'harness-multiagente';dest=base/'models'/'Qwen_Qwen3-0.6B-Q4_K_M.gguf'
URL='https://huggingface.co/bartowski/Qwen_Qwen3-0.6B-GGUF/resolve/main/Qwen_Qwen3-0.6B-Q4_K_M.gguf?download=true'
EXPECTED='9acfc1e001311f34b4252001b626f2e466d592a42065f66571bff3790d4e1b14'
def main():
    dest.parent.mkdir(parents=True,exist_ok=True)
    if dest.exists():
        h=hashlib.sha256(dest.read_bytes()).hexdigest()
        if h==EXPECTED:print(f'Modelo ya verificado: {dest}');return
        print('Archivo existente con hash distinto; se descargará otra vez.')
    tmp=dest.with_suffix('.download')
    req=urllib.request.Request(URL,headers={'User-Agent':'Harness-Desktop/0.1'})
    try:
      with urllib.request.urlopen(req,timeout=60) as r,open(tmp,'wb') as f:
        total=int(r.headers.get('Content-Length','0'));done=0
        while True:
          chunk=r.read(1024*1024)
          if not chunk:break
          f.write(chunk);done+=len(chunk)
          if done%(20*1024*1024)<1024*1024:print(f'Descargado {done/1024/1024:.0f} MB'+(f' / {total/1024/1024:.0f} MB' if total else ''),flush=True)
      h=hashlib.sha256(tmp.read_bytes()).hexdigest()
      if h!=EXPECTED:tmp.unlink(missing_ok=True);raise RuntimeError(f'Hash SHA-256 incorrecto: {h}')
      tmp.replace(dest);print(f'Qwen instalado y verificado: {dest}')
    except Exception:
      tmp.unlink(missing_ok=True);raise
if __name__=='__main__':
 try:main()
 except Exception as e:print('Error de instalación:',e);sys.exit(1)
