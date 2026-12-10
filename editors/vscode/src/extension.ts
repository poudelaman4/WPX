import * as vscode from "vscode";
import { spawn, ChildProcessWithoutNullStreams } from "child_process";

// WPX extension client (9.3 shell + 9.4 LSP bridge).
//
// The language server is the `wpx lsp` subcommand of the wpx binary
// (settings: wpx.path, default "wpx" on PATH). This client hand-rolls
// the JSON-RPC framing over the server's stdio so the extension stays
// dependency-free: full document sync, publishDiagnostics forwarding,
// and completion requests.

interface LspRange {
  start: { line: number; character: number };
  end: { line: number; character: number };
}

interface LspDiagnostic {
  range: LspRange;
  severity?: number;
  code?: string;
  message: string;
}

interface LspCompletionItem {
  label: string;
  kind?: number;
}

class WpxLspClient {
  private proc: ChildProcessWithoutNullStreams | null = null;
  private buffer: Buffer = Buffer.alloc(0);
  private nextId = 1;
  private pending = new Map<number, (msg: any) => void>();
  private diagnostics: vscode.DiagnosticCollection;

  constructor(private output: vscode.OutputChannel) {
    this.diagnostics = vscode.languages.createDiagnosticCollection("wpx");
  }

  start(rootUri: string): void {
    if (this.proc) {
      return;
    }
    const bin =
      vscode.workspace
        .getConfiguration("wpx")
        .get<string>("path", "wpx") || "wpx";
    this.output.appendLine(`starting ${bin} lsp`);
    this.proc = spawn(bin, ["lsp"], { stdio: ["pipe", "pipe", "pipe"] });
    this.proc.stdout.on("data", (chunk: Buffer) => this.onData(chunk));
    this.proc.stderr.on("data", (d: Buffer) =>
      this.output.appendLine(`[wpx-lsp] ${d.toString().trimEnd()}`)
    );
    this.proc.on("error", (e: Error) =>
      this.output.appendLine(`failed to start ${bin} lsp: ${e.message} (is wpx on PATH? set wpx.path)`)
    );
    this.proc.on("close", (code) => {
      this.output.appendLine(`wpx lsp exited (${code})`);
      this.proc = null;
    });
    this.sendRequest("initialize", {
      rootUri,
      capabilities: {},
      workspaceFolders: [{ uri: rootUri, name: "workspace" }],
    }).then(() => {
      this.sendNotification("initialized", {});
    });
  }

  stop(): void {
    if (!this.proc) {
      return;
    }
    this.sendRequest("shutdown", null).catch(() => undefined);
    this.sendNotification("exit", null);
    this.proc.kill();
    this.proc = null;
  }

  private onData(chunk: Buffer): void {
    this.buffer = Buffer.concat([this.buffer, chunk]);
    for (;;) {
      const headerEnd = this.buffer.indexOf("\r\n\r\n");
      if (headerEnd < 0) {
        return;
      }
      const header = this.buffer.subarray(0, headerEnd).toString("ascii");
      const match = /Content-Length:\s*(\d+)/i.exec(header);
      if (!match) {
        this.buffer = this.buffer.subarray(headerEnd + 4);
        continue;
      }
      const len = parseInt(match[1], 10);
      const start = headerEnd + 4;
      if (this.buffer.length < start + len) {
        return;
      }
      const body = this.buffer.subarray(start, start + len).toString("utf8");
      this.buffer = this.buffer.subarray(start + len);
      let msg: any;
      try {
        msg = JSON.parse(body);
      } catch {
        continue;
      }
      this.handleMessage(msg);
    }
  }

  private handleMessage(msg: any): void {
    if (msg.method === "textDocument/publishDiagnostics") {
      const uri = vscode.Uri.parse(msg.params.uri);
      const items: LspDiagnostic[] = msg.params.diagnostics ?? [];
      const diags = items.map((d) => {
        const severity =
          d.severity === 2
            ? vscode.DiagnosticSeverity.Warning
            : vscode.DiagnosticSeverity.Error;
        const diag = new vscode.Diagnostic(
          new vscode.Range(
            d.range.start.line,
            d.range.start.character,
            d.range.end.line,
            d.range.end.character
          ),
          d.message,
          severity
        );
        if (d.code) {
          diag.code = d.code;
        }
        diag.source = "wpx";
        return diag;
      });
      this.diagnostics.set(uri, diags);
      return;
    }
    if (typeof msg.id === "number") {
      const resolve = this.pending.get(msg.id);
      if (resolve) {
        this.pending.delete(msg.id);
        resolve(msg);
      }
    }
  }

  private sendRaw(body: string): void {
    if (!this.proc) {
      return;
    }
    this.proc.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
  }

  private sendNotification(method: string, params: any): void {
    this.sendRaw(JSON.stringify({ jsonrpc: "2.0", method, params }));
  }

  private sendRequest(method: string, params: any): Promise<any> {
    const id = this.nextId++;
    return new Promise((resolve) => {
      this.pending.set(id, resolve);
      this.sendRaw(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
    });
  }

  didOpen(doc: vscode.TextDocument): void {
    this.sendNotification("textDocument/didOpen", {
      textDocument: {
        uri: doc.uri.toString(),
        languageId: "wpx",
        version: doc.version,
        text: doc.getText(),
      },
    });
  }

  didChange(doc: vscode.TextDocument): void {
    this.sendNotification("textDocument/didChange", {
      textDocument: { uri: doc.uri.toString(), version: doc.version },
      contentChanges: [{ text: doc.getText() }],
    });
  }

  didClose(doc: vscode.TextDocument): void {
    this.sendNotification("textDocument/didClose", {
      textDocument: { uri: doc.uri.toString() },
    });
    this.diagnostics.delete(doc.uri);
  }

  async completion(
    doc: vscode.TextDocument,
    position: vscode.Position
  ): Promise<vscode.CompletionItem[]> {
    const msg = await this.sendRequest("textDocument/completion", {
      textDocument: { uri: doc.uri.toString() },
      position: { line: position.line, character: position.character },
    });
    const items: LspCompletionItem[] = msg?.result?.items ?? [];
    return items.map((it) => {
      const item = new vscode.CompletionItem(it.label, it.kind as vscode.CompletionItemKind);
      return item;
    });
  }

  dispose(): void {
    this.stop();
    this.diagnostics.dispose();
  }
}

export function activate(context: vscode.ExtensionContext): void {
  const output = vscode.window.createOutputChannel("WPX");
  const client = new WpxLspClient(output);

  const folder = vscode.workspace.workspaceFolders?.[0];
  if (folder) {
    client.start(folder.uri.toString());
  }

  context.subscriptions.push(
    output,
    vscode.workspace.onDidOpenTextDocument((doc) => {
      if (doc.languageId === "wpx") {
        client.didOpen(doc);
      }
    }),
    vscode.workspace.onDidChangeTextDocument((e) => {
      if (e.document.languageId === "wpx") {
        client.didChange(e.document);
      }
    }),
    vscode.workspace.onDidCloseTextDocument((doc) => {
      if (doc.languageId === "wpx") {
        client.didClose(doc);
      }
    }),
    vscode.languages.registerCompletionItemProvider(
      { language: "wpx" },
      {
        provideCompletionItems: (doc, position) => client.completion(doc, position),
      },
      ".",
      ":"
    ),
    vscode.commands.registerCommand("wpx.build", () => runCli(output, ["build"])),
    vscode.commands.registerCommand("wpx.check", () => runCli(output, ["check"])),
    { dispose: () => client.dispose() }
  );

  // Sync already-open wpx documents.
  for (const doc of vscode.workspace.textDocuments) {
    if (doc.languageId === "wpx") {
      client.didOpen(doc);
    }
  }
}

function runCli(output: vscode.OutputChannel, args: string[]): void {
  const folder = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? ".";
  const bin =
    vscode.workspace.getConfiguration("wpx").get<string>("path", "wpx") || "wpx";
  output.appendLine(`$ ${bin} ${args.join(" ")}`);
  output.show(true);
  const child = spawn(bin, args, { cwd: folder });
  child.stdout.on("data", (d: Buffer) => output.append(d.toString()));
  child.stderr.on("data", (d: Buffer) => output.append(d.toString()));
  child.on("error", (e: Error) =>
    output.appendLine(`failed to run ${bin}: ${e.message} (set wpx.path)`)
  );
}

export function deactivate(): void {}
