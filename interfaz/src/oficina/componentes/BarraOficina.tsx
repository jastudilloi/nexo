import type { UsuarioPublico } from '@compartido/tipos/dominio';
import type { VistaOficina } from '@oficina/estado/useNexoOficina';
import { AppWindow, Download, LogOut, PlusCircle, RefreshCw, Ticket } from 'lucide-react';

interface PropsBarraOficina {
  vista: VistaOficina;
  alCambiarVista: (vista: VistaOficina) => void;
  usuario: UsuarioPublico | null;
  ticketsAbiertos: number;
  versionApp: string;
  hayActualizacion: boolean;
  buscandoActualizacion: boolean;
  alBuscarActualizacion: () => void;
  alNuevoTicket: () => void;
  alCerrarSesion: () => void;
}

export function BarraOficina({
  vista,
  alCambiarVista,
  usuario,
  ticketsAbiertos,
  versionApp,
  hayActualizacion,
  buscandoActualizacion,
  alBuscarActualizacion,
  alNuevoTicket,
  alCerrarSesion,
}: PropsBarraOficina) {
  return (
    <header className="vidrio-barra flex h-14 shrink-0 items-center justify-between gap-3 px-4">
      <div className="flex items-center gap-4">
        <div className="flex items-center gap-2.5">
          <div className="nexo-btn-primario flex h-8 w-8 items-center justify-center rounded-xl text-xs font-bold">
            NO
          </div>
          <div>
            <span className="block text-sm font-semibold text-zinc-100">Nexo Oficina</span>
            <span className="block text-[10px] text-zinc-400">Aplicaciones y Soporte</span>
          </div>
        </div>

        <nav className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => alCambiarVista('catalogo')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              vista === 'catalogo'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <AppWindow className="h-3.5 w-3.5" />
            En Producción
          </button>
          <button
            type="button"
            onClick={() => alCambiarVista('tickets')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              vista === 'tickets'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <Ticket className="h-3.5 w-3.5" />
            Mis Tickets
            {ticketsAbiertos > 0 && (
              <span className="nexo-insignia-acento rounded-full px-1.5 py-0.2 text-[10px] font-semibold">
                {ticketsAbiertos}
              </span>
            )}
          </button>
        </nav>
      </div>

      <div className="flex items-center gap-2.5">
        <button
          type="button"
          onClick={alNuevoTicket}
          className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-3.5 py-1.5 text-xs font-medium"
        >
          <PlusCircle className="h-3.5 w-3.5" />
          Nuevo ticket
        </button>

        {usuario && (
          <div className="hidden text-right sm:block">
            <span className="block text-xs font-medium text-zinc-200">
              {usuario.nombre_mostrar}
            </span>
            {usuario.area && (
              <span className="block text-[10px] text-zinc-400">{usuario.area}</span>
            )}
          </div>
        )}

        <button
          type="button"
          disabled={buscandoActualizacion}
          onClick={alBuscarActualizacion}
          className="vidrio-pildora relative inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1.5 text-[11px] text-zinc-300 disabled:opacity-60"
          title={`Buscar actualizaciones (v${versionApp})`}
        >
          {buscandoActualizacion ? (
            <RefreshCw className="h-3.5 w-3.5 animate-spin text-sky-300" />
          ) : (
            <Download className={`h-3.5 w-3.5 ${hayActualizacion ? 'text-sky-300' : ''}`} />
          )}
          <span className="hidden lg:inline">v{versionApp}</span>
          {hayActualizacion && !buscandoActualizacion && (
            <span className="h-1.5 w-1.5 rounded-full bg-sky-400" />
          )}
        </button>

        <button
          type="button"
          onClick={alCerrarSesion}
          className="vidrio-pildora rounded-xl p-2 text-zinc-300 hover:text-red-300"
          title="Cerrar sesión"
        >
          <LogOut className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
}
