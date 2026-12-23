import { contextBridge, ipcRenderer } from 'electron';

export interface AppInfo {
  defaultOutputDir: string;
  rustBinaryPath: string;
  rustBinaryExists: boolean;
  platform: string;
  version: string;
}

contextBridge.exposeInMainWorld('terraforge', {
  minimize: () => ipcRenderer.send('window:minimize'),
  maximize: () => ipcRenderer.send('window:maximize'),
  close: () => ipcRenderer.send('window:close'),
  getAppInfo: (): Promise<AppInfo> => ipcRenderer.invoke('app:get-info'),
  pickFolder: (currentPath?: string): Promise<string | null> =>
    ipcRenderer.invoke('dialog:pick-folder', currentPath),
  openPath: (targetPath: string): Promise<boolean> =>
    ipcRenderer.invoke('shell:open-path', targetPath),
  readImageDataUrl: (filePath: string): Promise<string | null> =>
    ipcRenderer.invoke('fs:read-image-dataurl', filePath),
  generateWorld: (config: unknown) => ipcRenderer.invoke('engine:generate', config),
  cancelGeneration: () => ipcRenderer.invoke('engine:cancel'),
  onEngineEvent: (callback: (event: Record<string, unknown>) => void) => {
    const listener = (_e: Electron.IpcRendererEvent, data: Record<string, unknown>) =>
      callback(data);
    ipcRenderer.on('engine:event', listener);
    return () => ipcRenderer.removeListener('engine:event', listener);
  },
  checkForUpdates: () => ipcRenderer.invoke('updater:check'),
  downloadUpdate: () => ipcRenderer.invoke('updater:download'),
  installUpdate: () => ipcRenderer.invoke('updater:install'),
  onUpdaterEvent: (callback: (event: Record<string, unknown>) => void) => {
    const listener = (_e: Electron.IpcRendererEvent, data: Record<string, unknown>) =>
      callback(data);
    ipcRenderer.on('updater:event', listener);
    return () => ipcRenderer.removeListener('updater:event', listener);
  },
});
