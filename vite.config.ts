import path from 'node:path';
import react from '@vitejs/plugin-react-swc';
import { defineConfig, loadEnv } from 'vite';

// https://vitejs.dev/config/
export default defineConfig(({ mode }) => {
  const { CLIENT_PORT } = loadEnv(mode, process.cwd(), 'CLIENT');
  const server = { port: Number(CLIENT_PORT), host: true };

  return {
    envPrefix: ['CLIENT', 'SERVER'],
    plugins: [react()],
    resolve: {
      alias: {
        '@': path.resolve('./src/client'),
      },
    },
    server,
    preview: server,
  };
});
