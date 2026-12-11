import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import fs from 'node:fs';
import path from 'node:path';

/**
 * Plugin ligero para servir la entrada HTML correspondiente en dev y
 * renombrar el HTML compilado a `index.html` dentro de `dist-dev/` o `dist-oficina/`.
 */
function entradaNexoPlugin(nombreHtml: string, outDir: string): Plugin {
  return {
    name: 'nexo-entrada-aislada',
    configureServer(servidor) {
      servidor.middlewares.use((req, _res, next) => {
        if (req.url === '/' || req.url === '/index.html') {
          req.url = `/${nombreHtml}`;
        }
        next();
      });
    },
    closeBundle() {
      const rutaSalida = path.resolve(__dirname, outDir);
      const origen = path.join(rutaSalida, nombreHtml);
      const destino = path.join(rutaSalida, 'index.html');
      if (fs.existsSync(origen)) {
        if (fs.existsSync(destino)) fs.unlinkSync(destino);
        fs.renameSync(origen, destino);
      }
    },
  };
}

export default defineConfig(({ mode }) => {
  const esOficina = mode === 'oficina';
  const nombreHtml = esOficina ? 'oficina.html' : 'dev.html';
  const outDir = esOficina ? 'dist-oficina' : 'dist-dev';

  return {
    plugins: [react(), tailwindcss(), entradaNexoPlugin(nombreHtml, outDir)],
    clearScreen: false,
    resolve: {
      alias: {
        '@compartido': path.resolve(__dirname, 'src/compartido'),
        '@dev': path.resolve(__dirname, 'src/dev'),
        '@oficina': path.resolve(__dirname, 'src/oficina'),
      },
    },
    server: {
      port: esOficina ? 4721 : 4720,
      strictPort: true,
    },
    build: {
      outDir,
      emptyOutDir: true,
      rollupOptions: {
        input: path.resolve(__dirname, nombreHtml),
      },
    },
  };
});
