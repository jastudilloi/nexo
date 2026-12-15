//! Puente unificado de comunicación hacia Tauri v2, diálogos nativos y apertura de enlaces.

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open as abrirDialogo } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';

/** Invoca un comando Tauri tipado propagando mensajes legibles de `ErrorDominio`. */
export async function invocarTauri<T>(
  comando: string,
  argumentos?: Record<string, unknown>
): Promise<T> {
  try {
    return await invoke<T>(comando, argumentos);
  } catch (err) {
    throw new Error(extraerMensajeError(err));
  }
}

/** Suscribe a un evento emitido desde el backend Rust de Tauri. */
export async function escucharEventoTauri<T>(
  nombreEvento: string,
  manejador: (carga: T) => void
): Promise<UnlistenFn> {
  return listen<T>(nombreEvento, (ev) => manejador(ev.payload));
}

/** Abre una URL externa HTTP/HTTPS segura en el navegador predeterminado del sistema operativo. */
export async function abrirEnlaceExterno(url: string): Promise<void> {
  const limpia = url.trim();
  if (!limpia) return;

  let analizada: URL;
  try {
    analizada = new URL(limpia);
  } catch {
    return;
  }

  if (analizada.protocol !== 'http:' && analizada.protocol !== 'https:') {
    return;
  }

  try {
    await openUrl(analizada.toString());
  } catch {
    window.open(analizada.toString(), '_blank', 'noopener,noreferrer');
  }
}

/** Abre el selector nativo de carpetas de Windows para vincular un proyecto local. */
export async function seleccionarCarpetaLocal(): Promise<string | null> {
  const resultado = await abrirDialogo({
    directory: true,
    multiple: false,
    title: 'Seleccionar carpeta del proyecto',
  });
  return typeof resultado === 'string' ? resultado : null;
}

/** Extrae un mensaje claro desde errores estructurados `{ codigo, mensaje }` o strings. */
export function extraerMensajeError(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err && typeof err === 'object') {
    const obj = err as Record<string, unknown>;
    if (typeof obj.mensaje === 'string' && obj.mensaje.trim()) {
      return obj.mensaje;
    }
    if (typeof obj.message === 'string' && obj.message.trim()) {
      return obj.message;
    }
  }
  return 'Ocurrió un error inesperado al comunicarse con el núcleo nativo.';
}
