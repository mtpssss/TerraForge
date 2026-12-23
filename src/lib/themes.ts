import { ThemeMode } from '../types';

export function applyTheme(mode: ThemeMode) {
  const root = document.documentElement;
  const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
  const isDark = mode === 'dark' || (mode === 'system' && prefersDark);
  root.classList.toggle('dark', isDark);
}

export function subscribeSystemTheme(mode: ThemeMode, onChange?: () => void) {
  const mq = window.matchMedia('(prefers-color-scheme: dark)');
  const handler = () => {
    if (mode === 'system') {
      applyTheme('system');
      onChange?.();
    }
  };
  mq.addEventListener('change', handler);
  return () => mq.removeEventListener('change', handler);
}
