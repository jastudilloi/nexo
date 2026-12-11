import { BannerActualizacion } from '@compartido/componentes/BannerActualizacion';
import { NotificacionToast } from '@compartido/componentes/NotificacionToast';
import { useActualizador } from '@compartido/estado/useActualizador';
import { BarraOficina } from '@oficina/componentes/BarraOficina';
import { CatalogoProduccion } from '@oficina/componentes/CatalogoProduccion';
import { FormularioTicket } from '@oficina/componentes/FormularioTicket';
import { ListaTicketsOficina } from '@oficina/componentes/ListaTicketsOficina';
import { PantallaConexion } from '@oficina/componentes/PantallaConexion';
import { useNexoOficina } from '@oficina/estado/useNexoOficina';
import { comandosOficina } from '@oficina/servicios/comandos_oficina';
import { useState } from 'react';

export function AplicacionOficina() {
  const ofi = useNexoOficina();
  const actualizador = useActualizador(ofi.notificar);
  const [formularioAbierto, setFormularioAbierto] = useState(false);
  const [appPreseleccionada, setAppPreseleccionada] = useState('');
  const [ticketSeleccionadoId, setTicketSeleccionadoId] = useState<number | null>(null);

  if (ofi.cargando) {
    return (
      <div className="vidrio-marco flex h-screen items-center justify-center text-sm text-zinc-300">
        Iniciando Nexo Oficina...
      </div>
    );
  }

  if (!ofi.sesion.autenticada) {
    return (
      <div className="vidrio-marco flex h-screen flex-col overflow-hidden text-zinc-100">
        <BannerActualizacion
          info={actualizador.info}
          instalando={actualizador.instalando}
          progreso={actualizador.progreso}
          oculto={actualizador.oculto}
          alInstalar={actualizador.instalarActualizacion}
          alOcultar={actualizador.ocultarBanner}
        />
        <div className="min-h-0 flex-1 overflow-y-auto">
          <PantallaConexion
            config={ofi.config}
            alConectado={async (nuevaSesion) => {
              ofi.setSesion(nuevaSesion);
              await ofi.recargarDatos();
              ofi.notificar('exito', 'Conectado a Nexo Oficina.');
            }}
            alNotificar={ofi.notificar}
          />
        </div>
        <NotificacionToast mensajes={ofi.toasts} alCerrar={ofi.cerrarToast} />
      </div>
    );
  }

  return (
    <div className="vidrio-marco flex h-screen flex-col overflow-hidden text-zinc-100">
      <BarraOficina
        vista={ofi.vista}
        alCambiarVista={ofi.setVista}
        usuario={ofi.sesion.usuario}
        ticketsAbiertos={ofi.ticketsAbiertos}
        versionApp={actualizador.versionActual}
        hayActualizacion={Boolean(actualizador.info?.disponible)}
        buscandoActualizacion={actualizador.buscando}
        alBuscarActualizacion={() => void actualizador.buscarActualizacion(true)}
        alNuevoTicket={() => {
          setAppPreseleccionada(ofi.apps[0]?.clave_sync ?? '');
          setFormularioAbierto(true);
        }}
        alCerrarSesion={async () => {
          const est = await comandosOficina.cerrarSesion();
          ofi.setSesion(est);
        }}
      />

      <BannerActualizacion
        info={actualizador.info}
        instalando={actualizador.instalando}
        progreso={actualizador.progreso}
        oculto={actualizador.oculto}
        alInstalar={actualizador.instalarActualizacion}
        alOcultar={actualizador.ocultarBanner}
      />

      {ofi.vista === 'catalogo' ? (
        <CatalogoProduccion
          apps={ofi.apps}
          alRefrescar={ofi.recargarDatos}
          alReportarApp={(claveSync) => {
            setAppPreseleccionada(claveSync);
            setFormularioAbierto(true);
          }}
        />
      ) : (
        <ListaTicketsOficina
          tickets={ofi.tickets}
          apps={ofi.apps}
          ticketSeleccionadoId={ticketSeleccionadoId}
          alSeleccionarTicket={setTicketSeleccionadoId}
          alRefrescar={ofi.recargarDatos}
          alNuevoTicket={() => {
            setAppPreseleccionada(ofi.apps[0]?.clave_sync ?? '');
            setFormularioAbierto(true);
          }}
          alNotificar={ofi.notificar}
        />
      )}

      <FormularioTicket
        abierto={formularioAbierto}
        apps={ofi.apps}
        appInicialClave={appPreseleccionada}
        usuario={ofi.sesion.usuario}
        alCerrar={() => setFormularioAbierto(false)}
        alCreado={async (ticketId, codigo) => {
          await ofi.recargarDatos();
          setTicketSeleccionadoId(ticketId);
          ofi.setVista('tickets');
          ofi.notificar('exito', `Ticket ${codigo} enviado correctamente.`);
        }}
        alNotificar={ofi.notificar}
      />

      <NotificacionToast mensajes={ofi.toasts} alCerrar={ofi.cerrarToast} />
    </div>
  );
}
