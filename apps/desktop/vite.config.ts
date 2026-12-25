import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'node:path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@obelus/ui/styles.css': path.resolve(__dirname, '../../packages/ui/src/styles/index.css'),
      '@obelus/ui': path.resolve(__dirname, '../../packages/ui/src/index.ts'),
    },
  },
  server: {
    strictPort: true,
    port: 5174,
    host: '127.0.0.1',
    fs: {
      allow: [path.resolve(__dirname, '../..')],
    },
  },
  worker: {
    format: 'es',
  },
  build: {
    target: 'es2022',
    outDir: 'dist',
    emptyOutDir: true,
  },
});
