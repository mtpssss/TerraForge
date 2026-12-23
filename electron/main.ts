import { app, BrowserWindow, dialog, ipcMain, shell } from 'electron';
import { autoUpdater } from 'electron-updater';
import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';
import { spawn, ChildProcess } from 'child_process';

let mainWindow: BrowserWindow | null = null;
let activeChild: ChildProcess | null = null;

function resolveAppIcon(): string | undefined {
  const candidates = [
    path.join(app.getAppPath(), 'build', 'icon.ico'),
    path.join(app.getAppPath(), 'build', 'icon.png'),
    path.join(__dirname, '..', 'build', 'icon.ico'),
  ];
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  return undefined;
}

function resolveRustBinary(): string {
  const exeName = process.platform === 'win32' ? 'geo-core.exe' : 'geo-core';
  const candidates = [
    path.join(app.getAppPath(), 'rust-engine', 'target', 'release', exeName),
    path.join(process.resourcesPath || '', 'bin', exeName),
    path.join(__dirname, '..', 'rust-engine', 'target', 'release', exeName),
    path.join(__dirname, '..', 'rust-engine', 'target', 'debug', exeName),
  ];
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  return candidates[0];
}

function defaultOutputDir(): string {
  const appData = process.env.APPDATA;
  if (process.platform === 'win32' && appData) {
    const mcSaves = path.join(appData, '.minecraft', 'saves');
    if (fs.existsSync(mcSaves)) return mcSaves;
  } else if (process.platform === 'darwin') {
    const mcSaves = path.join(os.homedir(), 'Library', 'Application Support', 'minecraft', 'saves');
    if (fs.existsSync(mcSaves)) return mcSaves;
  } else {
    const mcSaves = path.join(os.homedir(), '.minecraft', 'saves');
    if (fs.existsSync(mcSaves)) return mcSaves;
  }
  const fallback = path.join(app.getPath('documents'), 'TerraForge Worlds');
  fs.mkdirSync(fallback, { recursive: true });
  return fallback;
}

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1440,
    height: 920,
    minWidth: 1120,
    minHeight: 720,
    center: true,
    show: false,
    frame: false,
    titleBarStyle: 'hidden',
    backgroundColor: '#09090b',
    icon: resolveAppIcon(),
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false,
    },
  });

  mainWindow.once('ready-to-show', () => {
    mainWindow?.show();
    mainWindow?.focus();
    mainWindow?.moveTop();
  });

  mainWindow.webContents.on('did-fail-load', (_e, code, desc, url) => {
    const line = `[${new Date().toISOString()}] did-fail-load ${code}: ${desc} (${url})\n`;
    fs.appendFileSync(path.join(app.getPath('userData'), 'terraforge.log'), line);
  });

  mainWindow.webContents.on('render-process-gone', (_e, details) => {
    const line = `[${new Date().toISOString()}] render-process-gone: ${JSON.stringify(details)}\n`;
    fs.appendFileSync(path.join(app.getPath('userData'), 'terraforge.log'), line);
  });

  const devUrl = process.env.VITE_DEV_SERVER_URL;
  if (devUrl) {
    mainWindow.loadURL(devUrl);
  } else {
    mainWindow.loadFile(path.join(__dirname, '..', 'dist', 'index.html'));
  }

  mainWindow.on('closed', () => {
    if (activeChild) {
      activeChild.kill();
      activeChild = null;
    }
    mainWindow = null;
  });
}

function setupAutoUpdater() {
  autoUpdater.autoDownload = false;
  autoUpdater.autoInstallOnAppQuit = true;

  const sendUpdate = (payload: Record<string, unknown>) => {
    mainWindow?.webContents.send('updater:event', payload);
  };

  autoUpdater.on('checking-for-update', () => sendUpdate({ status: 'checking' }));
  autoUpdater.on('update-available', (info) =>
    sendUpdate({ status: 'available', version: info.version, releaseNotes: info.releaseNotes }),
  );
  autoUpdater.on('update-not-available', () => sendUpdate({ status: 'not-available' }));
  autoUpdater.on('download-progress', (p) =>
    sendUpdate({ status: 'downloading', percent: Math.round(p.percent) }),
  );
  autoUpdater.on('update-downloaded', (info) =>
    sendUpdate({ status: 'downloaded', version: info.version }),
  );
  autoUpdater.on('error', (err) =>
    sendUpdate({ status: 'error', message: err?.message || String(err) }),
  );

  // Silent initial check when running packaged build
  if (app.isPackaged) {
    setTimeout(() => {
      autoUpdater.checkForUpdates().catch(() => {});
    }, 3500);
  }
}

ipcMain.handle('updater:check', async () => {
  if (!app.isPackaged) {
    mainWindow?.webContents.send('updater:event', {
      status: 'not-available',
      message: 'Dev build — auto-update checks GitHub Releases in packaged .exe',
    });
    return { ok: true, dev: true };
  }
  try {
    await autoUpdater.checkForUpdates();
    return { ok: true };
  } catch (err) {
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
});

ipcMain.handle('updater:download', async () => {
  try {
    await autoUpdater.downloadUpdate();
    return { ok: true };
  } catch (err) {
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
});

ipcMain.handle('updater:install', () => {
  autoUpdater.quitAndInstall(false, true);
});

app.whenReady().then(() => {
  createWindow();
  setupAutoUpdater();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});

// Window chrome IPC
ipcMain.on('window:minimize', () => mainWindow?.minimize());
ipcMain.on('window:maximize', () => {
  if (!mainWindow) return;
  if (mainWindow.isMaximized()) mainWindow.unmaximize();
  else mainWindow.maximize();
});
ipcMain.on('window:close', () => mainWindow?.close());

// System info & folder picker
ipcMain.handle('app:get-info', async () => {
  const rustBin = resolveRustBinary();
  return {
    defaultOutputDir: defaultOutputDir(),
    rustBinaryPath: rustBin,
    rustBinaryExists: fs.existsSync(rustBin),
    platform: process.platform,
    version: app.getVersion(),
  };
});

ipcMain.handle('dialog:pick-folder', async (_e, currentPath?: string) => {
  if (!mainWindow) return null;
  const res = await dialog.showOpenDialog(mainWindow, {
    title: 'Select Minecraft Saves or Export Folder',
    defaultPath: currentPath || defaultOutputDir(),
    properties: ['openDirectory', 'createDirectory'],
  });
  return res.canceled ? null : res.filePaths[0] || null;
});

ipcMain.handle('shell:open-path', async (_e, targetPath: string) => {
  if (!targetPath) return false;
  await shell.openPath(targetPath);
  return true;
});

ipcMain.handle('fs:read-image-dataurl', async (_e, filePath: string) => {
  try {
    if (!fs.existsSync(filePath)) return null;
    const buf = fs.readFileSync(filePath);
    const ext = path.extname(filePath).toLowerCase() === '.jpg' ? 'jpeg' : 'png';
    return `data:image/${ext};base64,${buf.toString('base64')}`;
  } catch {
    return null;
  }
});

// Rust engine runner with live NDJSON stdout streaming
ipcMain.handle('engine:cancel', async () => {
  if (activeChild) {
    activeChild.kill();
    activeChild = null;
    return true;
  }
  return false;
});

ipcMain.handle('engine:generate', async (_e, config: Record<string, unknown>) => {
  if (activeChild) {
    activeChild.kill();
    activeChild = null;
  }

  const rustBin = resolveRustBinary();
  if (!fs.existsSync(rustBin)) {
    throw new Error(`Rust binary not found at: ${rustBin}. Run "npm run build:rust".`);
  }

  const tmpDir = path.join(os.tmpdir(), 'terraforge-configs');
  fs.mkdirSync(tmpDir, { recursive: true });
  const cfgPath = path.join(tmpDir, `job-${Date.now()}.json`);
  fs.writeFileSync(cfgPath, JSON.stringify(config, null, 2), 'utf-8');

  return new Promise((resolve, reject) => {
    const child = spawn(rustBin, [cfgPath], {
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    activeChild = child;

    let stdoutBuf = '';
    let stderrBuf = '';
    let donePayload: unknown = null;

    child.stdout.on('data', (chunk: Buffer) => {
      stdoutBuf += chunk.toString('utf-8');
      const lines = stdoutBuf.split(/\r?\n/);
      stdoutBuf = lines.pop() || '';
      for (const line of lines) {
        if (!line.trim()) continue;
        try {
          const ev = JSON.parse(line);
          if (ev.type === 'done') {
            donePayload = ev;
          }
          mainWindow?.webContents.send('engine:event', ev);
        } catch {
          mainWindow?.webContents.send('engine:event', {
            type: 'log',
            message: line,
          });
        }
      }
    });

    child.stderr.on('data', (chunk: Buffer) => {
      const txt = chunk.toString('utf-8');
      stderrBuf += txt;
      mainWindow?.webContents.send('engine:event', {
        type: 'log',
        message: txt.trim(),
      });
    });

    child.on('error', (err) => {
      activeChild = null;
      fs.rmSync(cfgPath, { force: true });
      reject(err);
    });

    child.on('close', (code) => {
      activeChild = null;
      fs.rmSync(cfgPath, { force: true });
      if (donePayload) {
        resolve(donePayload);
      } else if (code === 0) {
        resolve({ type: 'done' });
      } else {
        reject(new Error(stderrBuf.trim() || `geo-core exited with code ${code}`));
      }
    });
  });
});
