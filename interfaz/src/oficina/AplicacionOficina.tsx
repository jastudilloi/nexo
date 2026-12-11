import { NotificacionToast } from '@compartido/componentes/NotificacionToast';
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
      <>
        <PantallaConexion
          config={ofi.config}
          alConectado={async (nuevaSesion) => {
            ofi.setSesion(nuevaSesion);
            await ofi.recargarDatos();
            ofi.notificar('exito', 'Conectado a Nexo Oficina.');
          }}
          alNotificar={ofi.notificar}
        />
        <NotificacionToast mensajes={ofi.toasts} alCerrar={ofi.cerrarToast} />
      </>
    );
  }

  return (
    <div className="vidrio-marco flex h-screen flex-col overflow-hidden text-zinc-100">
      <BarraOficina
        vista={ofi.vista}
        alCambiarVista={ofi.setVista}
        usuario={ofi.sesion.usuario}
        ticketsAbiertos={ofi.ticketsAbiertos}
        alNuevoTicket={() => {
          setAppPreseleccionada(ofi.apps[0]?.clave_sync ?? '');
          setFormularioAbierto(true);
        }}
        alCerrarSesion={async () => {
          const est = await comandosOficina.cerrarSesion();
          ofi.setSesion(est);
        }}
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
