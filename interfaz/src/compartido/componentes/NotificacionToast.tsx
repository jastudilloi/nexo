import { AlertCircle, CheckCircle2, Info, X } from 'lucide-react';

export interface MensajeToast {
  id: number;
  tipo: 'exito' | 'error' | 'info';
  texto: string;
}

interface PropsNotificacionToast {
  mensajes: MensajeToast[];
  alCerrar: (id: number) => void;
}

/** Pila discreta de notificaciones toast en la esquina inferior derecha. */
export function NotificacionToast({ mensajes, alCerrar }: PropsNotificacionToast) {
  if (mensajes.length === 0) return null;

  return (
    <div className="pointer-events-none fixed right-4 bottom-4 z-[70] flex max-w-sm flex-col gap-2">
      {mensajes.map((m) => (
        <div
          key={m.id}
          className="vidrio-modal animar-entrada pointer-events-auto flex items-start gap-2.5 rounded-xl px-3.5 py-2.5 text-xs text-zinc-100"
        >
          {m.tipo === 'exito' && <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />}
          {m.tipo === 'error' && <AlertCircle className="mt-0.5 h-4 w-4 shrink-0 text-red-400" />}
          {m.tipo === 'info' && <Info className="nexo-acento-texto mt-0.5 h-4 w-4 shrink-0" />}
          <span className="flex-1 leading-relaxed">{m.texto}</span>
          <button
            type="button"
            onClick={() => alCerrar(m.id)}
            className="text-zinc-400 hover:text-white"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      ))}
    </div>
  );
}
