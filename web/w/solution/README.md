## W

The challenge consisted of two parts:

1. Getting to XSS
2. Bypassing the closed Shadow DOM to exfiltrate the flag

## XSS
The path to XSS was simple - you can execute any WASM code, but without any imports. This can be exploited, because the browser JS runtime passes some imports anyway during the engine instantiation, see the excellent article here - https://phrack.org/issues/72/10_md#article.

## Bypassing the Shadow DOM
The bot writes the flag to the Notes section in the closed Shadow DOM. This prevents us from reading ti directly. Hovewer, it does not prevent from overwriting the global JavaScript objects, which in turn can leak the flag. For example, you can overwrite the setter on the textContent.

## Getting the flag
Combining these two exploits allows you to get the flag. One additional restriction appllies if you were solving the challenge during BtS - infra has no internet access, so you have to get the flag by creating a post with your user credentials. See gen_payload.py - it generates the JS code ready to be put into the WASM module.