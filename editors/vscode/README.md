# WPX for VS Code

Syntax highlighting, language configuration, and `WPX: Build` /
`WPX: Check` commands for `.wpx` files. Requires the `wpx` compiler
binary on your `PATH` (build the workspace in the WPX repo:
`cargo build` in `compiler/`, then put `target/debug` on your PATH,
or install a release build).

Diagnostics and autocomplete are provided by the `wpx lsp` language
server (milestone 9.4); source maps/debugging arrive in 9.5.

## Debugging generated PHP (9.5)

Every build emits source maps next to the generated PHP
(`<file>.php.map`, standard v3) plus a `wpx/sourcemap.json` index.
With the PHP Debug extension (Xdebug), breakpoints in `.wpx` files
resolve through those maps. Add a launch configuration like:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "WPX: debug generated plugin",
      "type": "php",
      "request": "launch",
      "program": "${workspaceFolder}/dist/<slug>/<slug>.php",
      "sourceMaps": true,
      "serverSourceRoot": "${workspaceFolder}",
      "pathMappings": {
        "/var/www/html/wp-content/plugins/<slug>": "${workspaceFolder}/dist/<slug>"
      }
    }
  ]
}
```

Breakpoint mapping is at declaration granularity in 9.5 (a breakpoint
anywhere in a declaration lands at its generated function). Without a
debugger, `wpx map <generated.php> <line>` resolves any generated line
back to its WPX source location.
