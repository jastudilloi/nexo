import '@compartido/estilos/vidrio_liquido.css';
import { AplicacionOficina } from '@oficina/AplicacionOficina';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <AplicacionOficina />
  </StrictMode>
);
