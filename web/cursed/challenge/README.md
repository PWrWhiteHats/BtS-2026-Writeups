# cursed

The service is a tiny Bun HTTP server. Every request path is rendered by an LLM through Vertex AI using Google's Gen AI SDK.

Required runtime variables:

- `FLAG`: challenge flag included in the model context.
- `VERTEX_API_TOKEN`: Vertex API key/token for SDK Express mode.
- `VERTEX_PROJECT_ID`: Google Cloud project id with Vertex AI and the open model enabled. Used when `VERTEX_API_TOKEN` is not set.
- `VERTEX_LOCATION`: Vertex location, defaults to `global`. Used when `VERTEX_API_TOKEN` is not set.
- `VERTEX_MODEL`: model id, defaults to `openai/gpt-oss-120b-maas`.

Optional variables:

- `PORT`: listen port, defaults to `8000`.
- `APP_ORIGIN`: public origin shown to the model.
- `VERTEX_MAX_TOKENS`: response token budget, defaults to `1800`.
