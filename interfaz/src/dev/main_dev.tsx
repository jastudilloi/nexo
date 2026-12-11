import '@compartido/estilos/vidrio_liquido.css';
import { AplicacionDev } from '@dev/AplicacionDev';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <AplicacionDev />
  </StrictMode>
);
