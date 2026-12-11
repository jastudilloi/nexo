import type { EstadoConexionVps } from '@compartido/tipos/dominio';
import type { VistaPrincipal } from '@dev/estado/useNexoDev';
import {
  Download,
  FolderKanban,
  Home,
  Inbox,
  Keyboard,
  RefreshCw,
  Search,
  Settings,
  Wifi,
  WifiOff,
} from 'lucide-react';

interface PropsBarraSuperior {
  vista: VistaPrincipal;
  alCambiarVista: (vista: VistaPrincipal) => void;
  iconoDataUrl: string | null;
  conexionVps: EstadoConexionVps;
  ticketsAbiertos: number;
  versionApp: string;
  hayActualizacion: boolean;
  buscandoActualizacion: boolean;
  alBuscarActualizacion: () => void;
  alAbrirPaleta: () => void;
  alAbrirAtajos: () => void;
  alAbrirAjustes: (tabInicial?: 'apariencia' | 'desarrollo' | 'vps') => void;
}

export function BarraSuperior({
  vista,
  alCambiarVista,
  iconoDataUrl,
  conexionVps,
  ticketsAbiertos,
  versionApp,
  hayActualizacion,
  buscandoActualizacion,
  alBuscarActualizacion,
  alAbrirPaleta,
  alAbrirAtajos,
  alAbrirAjustes,
}: PropsBarraSuperior) {
  return (
    <header className="vidrio-barra flex h-14 shrink-0 items-center justify-between gap-3 px-4">
      <div className="flex items-center gap-4">
        <button
          type="button"
          onClick={() => alCambiarVista('inicio')}
          className="flex items-center gap-2.5 text-left"
        >
          {iconoDataUrl ? (
            <img
              src={iconoDataUrl}
              alt="Nexo"
              className="h-8 w-8 rounded-xl border border-white/15 object-cover shadow-md"
            />
          ) : (
            <div className="nexo-btn-primario flex h-8 w-8 items-center justify-center rounded-xl text-sm font-bold">
              N
            </div>
          )}
          <div>
            <span className="block text-sm font-semibold tracking-tight text-zinc-100">Nexo</span>
            <span className="block text-[10px] text-zinc-400">Centro de mando</span>
          </div>
        </button>

        <nav className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => alCambiarVista('inicio')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              vista === 'inicio' ? 'nexo-pildora-activa text-white' : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <Home className="h-3.5 w-3.5" />
            Inicio
          </button>

          <button
            type="button"
            onClick={() => alCambiarVista('espacio')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              vista === 'espacio'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <FolderKanban className="h-3.5 w-3.5" />
            Proyectos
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
            <Inbox className="h-3.5 w-3.5" />
            Tickets Oficina
            {ticketsAbiertos > 0 && (
              <span className="nexo-insignia-acento rounded-full px-1.5 py-0.2 text-[10px] font-semibold">
                {ticketsAbiertos}
              </span>
            )}
          </button>
        </nav>
      </div>

      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={() => alAbrirAjustes('vps')}
          className={`vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1.5 text-[11px] font-medium ${
            conexionVps.conectada ? 'text-emerald-300' : 'text-zinc-400'
          }`}
          title={conexionVps.mensaje}
        >
          {conexionVps.conectada ? (
            <Wifi className="h-3.5 w-3.5 text-emerald-400" />
          ) : (
            <WifiOff className="h-3.5 w-3.5 text-zinc-500" />
          )}
          <span className="hidden sm:inline">
            {conexionVps.conectada ? 'VPS en línea' : 'Modo offline'}
          </span>
        </button>

        <button
          type="button"
          onClick={alAbrirPaleta}
          className="vidrio-pildora inline-flex items-center gap-2 rounded-xl px-3 py-1.5 text-xs text-zinc-300"
          title="Paleta de comandos (Ctrl+K)"
        >
          <Search className="h-3.5 w-3.5 text-zinc-400" />
          <span className="hidden md:inline">Buscar</span>
          <kbd className="rounded bg-white/10 px-1.5 py-0.5 text-[10px] text-zinc-300">Ctrl+K</kbd>
        </button>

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
          onClick={alAbrirAtajos}
          className="vidrio-pildora rounded-xl p-2 text-zinc-300"
          title="Atajos y Conventional Commits (?)"
        >
          <Keyboard className="h-3.5 w-3.5" />
        </button>

        <button
          type="button"
          onClick={() => alAbrirAjustes('apariencia')}
          className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-200"
        >
          <Settings className="h-3.5 w-3.5" />
          <span className="hidden sm:inline">Ajustes</span>
        </button>
      </div>
    </header>
  );
}
