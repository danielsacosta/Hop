import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import reactHooks from 'eslint-plugin-react-hooks';
import globals from 'globals';

export default tseslint.config(
  { ignores: ['dist', 'src-tauri', 'test-results', 'playwright-report', 'node_modules'] },
  js.configs.recommended,
  ...tseslint.configs.strict,
  {
    files: ['**/*.{ts,tsx}'],
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
    plugins: { 'react-hooks': reactHooks },
    rules: {
      ...reactHooks.configs.recommended.rules,
      // 12.3: solo src/ipc/ habla con Tauri.
      'no-restricted-imports': ['error', { patterns: [{ group: ['@tauri-apps/api', '@tauri-apps/api/*'], message: 'Usa src/ipc/ (spec 12.3).' }] }],
    },
  },
  // main.tsx solo importa eventos de Tauri en modo e2e, para el IPC falso.
  { files: ['src/ipc/**', 'src/main.tsx'], rules: { 'no-restricted-imports': 'off' } },
);
