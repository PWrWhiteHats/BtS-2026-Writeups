# Pokecollector

The application exposes its Git repository at `/.git`.

Dump the repository, inspect the history, and find the removed `.env` file. It contains the JWT signing key:

```sh
SECRET_KEY=pokedexy_long_123
```

Create a valid JWT with `sub` set to any username and a `pokes` entry containing Pokemon ID `150`, then call `/api/collection` with `Authorization: Bearer <token>`. The server returns the Mewtwo value from the runtime environment, which is the flag.
