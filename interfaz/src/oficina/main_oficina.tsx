import '@compartido/estilos/vidrio_liquido.css';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

function MarcadorOficina() {
  return (
    <div className="vidrio-marco flex h-screen items-center justify-center p-6 text-zinc-200">
      <div className="vidrio-tarjeta rounded-2xl px-6 py-5 text-center">
        <h1 className="text-lg font-semibold">Nexo Oficina</h1>
        <p className="mt-1 text-sm text-zinc-400">
          Módulo de oficina listo para completarse en la Fase 4.
        </p>
      </div>
    </div>
  );
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <MarcadorOficina />
  </StrictMode>
);
