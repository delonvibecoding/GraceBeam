// Thin wrapper over the Tauri globals (withGlobalTauri = true).
const T = window.__TAURI__;

export const invoke = (cmd, args) => T.core.invoke(cmd, args);
export const listen = (event, cb) => T.event.listen(event, (e) => cb(e.payload));
export const fileSrc = (path) => (path ? T.core.convertFileSrc(path) : '');
