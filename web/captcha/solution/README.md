```bash
uv venv --python 3.12   
uv pip install torch torchvision torchaudio --index-url https://download.pytorch.org/whl/cu118  
uv pip install texteller
uv pip install "texteller[onnxruntime-gpu]"
uv pip install antlr4-python3-runtime==4.11
```