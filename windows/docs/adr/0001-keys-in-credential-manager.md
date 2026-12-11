# Store named keys in Windows Credential Manager

The launcher keeps each named GPUtw API key in Windows Credential Manager, protected by DPAPI for the current Windows user, and injects the selected key into the MCP worker's environment only when it starts the worker. Until now the key lived in plain text, either in the MCP client's config file or in `HKCU\Environment`. In `HKCU\Environment`, Windows also passes it to every program the user starts. Both of these remain as fallbacks for compatibility, but they are no longer the recommended setup.

## Considered Options

- **Plain-text keyring file under `%LOCALAPPDATA%`**: simple, but anything running as the user, or any backup or sync of the profile, reads every key at once.
- **DPAPI-encrypted file of our own**: the same protection as Credential Manager, but our own format to maintain, and the user cannot see or remove it with the standard Windows tools.
- **Keep `GPUTW_API_KEY` only**: cannot hold more than one key, so MCP clients cannot choose between keys.
