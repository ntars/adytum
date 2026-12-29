// Adytum VS Code extension: LSP client for `adytum lsp`, diagnostics and a
// "Run Current File" command (`adytum run <file>`).
const vscode = require("vscode");
const cp = require("child_process");

let client = null;
let output = null;

function binary() {
  return vscode.workspace.getConfiguration("adytum").get("binary", "adytum");
}

function activate(context) {
  output = vscode.window.createOutputChannel("Adytum");

  // Language server client (diagnostics, hover, definition, completion, ...).
  try {
    const { LanguageClient } = require("vscode-languageclient/node");
    client = new LanguageClient(
      "adytum",
      "Adytum Language Server",
      { command: binary(), args: ["lsp"] },
      { documentSelector: [{ language: "adytum" }], outputChannel: output }
    );
    client.start();
  } catch (e) {
    output.appendLine("vscode-languageclient unavailable: " + e.message);
  }

  context.subscriptions.push(
    vscode.commands.registerCommand("adytum.runFile", () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor || editor.document.languageId !== "adytum") {
        vscode.window.showWarningMessage("Open an Adytum .m file first");
        return;
      }
      const file = editor.document.fileName;
      const res = cp.spawnSync(binary(), ["run", file], { encoding: "utf8" });
      output.show(true);
      output.appendLine("> " + binary() + " run " + file);
      if (res.stdout) output.append(res.stdout);
      if (res.stderr) output.append(res.stderr);
      if (res.status !== 0) {
        vscode.window.showErrorMessage("Adytum run failed (exit " + res.status + ")");
      }
    })
  );
}

function deactivate() {
  if (client) {
    const c = client;
    client = null;
    return c.stop();
  }
  return undefined;
}

module.exports = { activate, deactivate };
