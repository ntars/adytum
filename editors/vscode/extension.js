// Minimal VS Code LSP client for Adytum: spawns `adytum lsp`.
const { workspace, window } = require("vscode");
const cp = require("child_process");

let proc = null;
function start() {
  const bin = workspace.getConfiguration("adytum").get("binary", "adytum");
  try {
    proc = cp.spawn(bin, ["lsp"], { stdio: ["pipe", "pipe", "pipe"] });
  } catch (e) {
    window.showErrorMessage("adytum lsp failed to start: " + e);
  }
}
function stop() {
  if (proc) { proc.kill(); proc = null; }
}
module.exports = { activate: start, deactivate: stop };
