/** @type {import('tailwindcss').Config} */
export default {
  darkMode: 'class',
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', 'ui-sans-serif', 'system-ui', '-apple-system', 'sans-serif'],
        display: ['Space Grotesk', 'Inter', 'sans-serif'],
        mono: ['JetBrains Mono', 'Fira Code', 'Consolas', 'ui-monospace', 'monospace'],
      },
      colors: {
        primary: 'rgb(var(--rgb-bg-primary) / <alpha-value>)',
        secondary: 'rgb(var(--rgb-bg-secondary) / <alpha-value>)',
        tertiary: 'rgb(var(--rgb-bg-tertiary) / <alpha-value>)',
        elevated: 'rgb(var(--rgb-bg-elevated) / <alpha-value>)',
        ink: {
          primary: 'rgb(var(--rgb-text-primary) / <alpha-value>)',
          secondary: 'rgb(var(--rgb-text-secondary) / <alpha-value>)',
          muted: 'rgb(var(--rgb-text-muted) / <alpha-value>)',
          inverse: 'rgb(var(--rgb-text-inverse) / <alpha-value>)',
        },
        accent: {
          DEFAULT: 'rgb(var(--rgb-accent-primary) / <alpha-value>)',
          hover: 'rgb(var(--rgb-accent-hover) / <alpha-value>)',
        },
      },
    },
  },
  plugins: [],
};
