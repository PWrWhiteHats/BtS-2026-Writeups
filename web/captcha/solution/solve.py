import sys

import requests
import re
import base64
from io import BytesIO

import jwt

from PIL import Image
from texteller import load_model, load_tokenizer, img2latex

from sympy.parsing.latex import parse_latex
from sympy import Symbol

print("Loading model...")
model = load_model(use_onnx=False)
print("Loading tokenizer...")
tokenizer = load_tokenizer()
print("Model and tokenizer loaded.")

address = "https://captcha.bts-dev.ush.pw/"
token = None

while True:
    req = requests.get(address, cookies={'token': token} if token else {})
    chal = req.cookies.get('challenge')
    token = req.cookies.get('token')
    txt = req.text
    png = re.findall(r"data:image/png;base64,(.*)\"", txt)[0]
    img = Image.open(BytesIO(base64.b64decode(png)))
    img.save("tmp.png")
    
    print("Model evaluation...")
    latex = img2latex(model, tokenizer, ["tmp.png"])[0][2:-2]
    print("End Model evaluation...")
    
    print(f"Extracted LaTeX: {latex}")

    print("Evaluating expression...")
    try:
        expr = parse_latex(latex)
        result = expr.evalf()
    except Exception as e:
        print(f"Error parsing LaTeX: {e}")
        continue
    print("End evaluating expression...")

    print(f"Expression: {expr}")
    print(f"Result: {result}")

    response = requests.post(address, data={'answer': str(result)}, cookies={'challenge': chal, 'token': token} if token else {})
    if response.status_code == 200:
        print("+++ \033[0;32mOK Success!\033[0m  +++")
        print(f"Response: {response.text}")
        print(f"Challenge: {response.cookies.get('challenge')}")
        token = response.cookies.get('token')
        print(f"Token: \033[0;32m{jwt.decode(token, options={"verify_signature": False}).get('count', 'N/A')}\033[0m solves")
        if "btsctf" in response.text.lower():
            print("\n\n*** \033[0;34mFLAG FOUND! \033[0m ***\n\n")
            sys.exit(0)
    else:
        token = None
        print("*** \033[0;31mFAIL Failed, trying again... \033[0m ***")