import { abrirEnlaceExterno } from '@compartido/api/puente_tauri';
import type { AjustesNexo, Proyecto } from '@compartido/tipos/dominio';
import { PRESETS_AGENTE_IA, resolverAgenteIaEfectivo } from '@compartido/utilidades/temas';
import { BookOpen, ExternalLink, Sparkles } from 'lucide-react';
import { useState } from 'react';

interface PropsPanelAgenteIa {
  proyecto: Proyecto;
  ajustes: AjustesNexo;
  alActualizarProyecto: (cambios: { agente_ia?: string; url_notebook_ia?: string }) => Promise<void>;
}

export function PanelAgenteIa({
  proyecto,
  ajustes,
  alActualizarProyecto,
}: PropsPanelAgenteIa) {
  const [urlNotebook, setUrlNotebook] = useState(proyecto.url_notebook_ia);
  const efectivo = resolverAgenteIaEfectivo(proyecto.agente_ia, ajustes);

  return (
    <div className="space-y-4">
      <div className="vidrio-interno space-y-3 rounded-xl p-4">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <Sparkles className="nexo-acento-texto h-4 w-4" />
            <div>
              <h3 className="text-sm font-semibold text-zinc-100">Asistente de IA del proyecto</h3>
              <p className="text-[11px] text-zinc-400">
                Activo: <strong className="text-zinc-200">{efectivo.nombre}</strong>
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={() => void abrirEnlaceExterno(efectivo.url)}
            className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-medium"
          >
            <ExternalLink className="h-3.5 w-3.5" />
            Abrir {efectivo.nombre}
          </button>
        </div>

        <div className="flex flex-wrap gap-1.5">
          <button
            type="button"
            onClick={() => void alActualizarProyecto({ agente_ia: '' })}
            className={`rounded-lg px-2.5 py-1 text-xs ${
              !proyecto.agente_ia
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            Usar predeterminado
          </button>
          {PRESETS_AGENTE_IA.map((a) => (
            <button
              key={a.id}
              type="button"
              onClick={() => void alActualizarProyecto({ agente_ia: a.id })}
              className={`rounded-lg px-2.5 py-1 text-xs ${
                proyecto.agente_ia === a.id
                  ? 'nexo-pildora-activa text-white'
                  : 'vidrio-pildora text-zinc-300'
              }`}
            >
              {a.etiqueta}
            </button>
          ))}
        </div>
      </div>

      <div className="vidrio-interno space-y-2.5 rounded-xl p-4">
        <div className="flex items-center gap-2">
          <BookOpen className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-sm font-semibold text-zinc-100">Notebook / Documentación</h3>
        </div>
        <div className="flex gap-2">
          <input
            value={urlNotebook}
            onChange={(ev) => setUrlNotebook(ev.target.value)}
            placeholder="https://notebooklm.google.com/..."
            className="vidrio-entrada flex-1 rounded-xl px-3 py-2 text-xs"
          />
          <button
            type="button"
            onClick={() => void alActualizarProyecto({ url_notebook_ia: urlNotebook.trim() })}
            className="vidrio-pildora rounded-xl px-3 py-2 text-xs text-zinc-200"
          >
            Guardar URL
          </button>
          {proyecto.url_notebook_ia && (
            <button
              type="button"
              onClick={() => void abrirEnlaceExterno(proyecto.url_notebook_ia)}
              className="nexo-btn-primario inline-flex items-center gap-1 rounded-xl px-3 py-2 text-xs font-medium"
            >
              <ExternalLink className="h-3.5 w-3.5" />
              Abrir
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
