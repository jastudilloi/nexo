import { extraerMensajeError } from '@compartido/api/puente_tauri';
import { BannerActualizacion } from '@compartido/componentes/BannerActualizacion';
import { NotificacionToast } from '@compartido/componentes/NotificacionToast';
import { useActualizador } from '@compartido/estado/useActualizador';
import type {
  CrearEventoCalendarioDto,
  CrearProyectoDto,
  CrearReleaseDto,
  EventoCalendario,
  Nota,
  Proyecto,
  TipoNota,
} from '@compartido/tipos/dominio';
import { BarraSuperior } from '@dev/componentes/BarraSuperior';
import { ModalAtajos } from '@dev/componentes/ModalAtajos';
import { PaletaComandos } from '@dev/componentes/PaletaComandos';
import {
  EspacioTrabajo,
  type PestanaCentroEspacio,
} from '@dev/componentes/espacio/EspacioTrabajo';
import { ModalAjustes } from '@dev/componentes/modales/ModalAjustes';
import { ModalDocumentarRelease } from '@dev/componentes/modales/ModalDocumentarRelease';
import { ModalEventoCalendario } from '@dev/componentes/modales/ModalEventoCalendario';
import { ModalProyecto } from '@dev/componentes/modales/ModalProyecto';
import { TableroInicio } from '@dev/componentes/tablero/TableroInicio';
import { BandejaTickets } from '@dev/componentes/tickets/BandejaTickets';
import { useNexoDev } from '@dev/estado/useNexoDev';
import { comandosDev } from '@dev/servicios/comandos_dev';
import { useEffect, useRef, useState } from 'react';

export function AplicacionDev() {
  const nexo = useNexoDev();
  const actualizador = useActualizador(nexo.notificar);
  const inputNotaRef = useRef<HTMLInputElement>(null);

  const [pestanaEspacio, setPestanaEspacio] = useState<PestanaCentroEspacio>('notas');
  const [claveRefrescoHistorial, setClaveRefrescoHistorial] = useState(0);

  const [paletaAbierta, setPaletaAbierta] = useState(false);
  const [atajosAbiertos, setAtajosAbiertos] = useState(false);
  const [ajustesAbiertos, setAjustesAbiertos] = useState(false);
  const [pestanaAjustes, setPestanaAjustes] = useState<'apariencia' | 'desarrollo' | 'vps'>(
    'apariencia'
  );
  const [modalProyectoAbierto, setModalProyectoAbierto] = useState(false);
  const [proyectoEditar, setProyectoEditar] = useState<Proyecto | null>(null);
  const [modalReleaseAbierto, setModalReleaseAbierto] = useState(false);
  const [modalEventoAbierto, setModalEventoAbierto] = useState(false);
  const [eventoEditar, setEventoEditar] = useState<EventoCalendario | null>(null);
  const [fechaEventoInicial, setFechaEventoInicial] = useState<string | undefined>(undefined);

  // Atajos de teclado globales
  useEffect(() => {
    const manejarTecla = (ev: KeyboardEvent) => {
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'k') {
        ev.preventDefault();
        setPaletaAbierta((v) => !v);
        return;
      }

      const tag = (ev.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

      if (ev.key === '?' || (ev.shiftKey && ev.key === '/')) {
        ev.preventDefault();
        setAtajosAbiertos(true);
      } else if (ev.key.toLowerCase() === 'n' && nexo.vista === 'espacio' && nexo.proyectoActivo) {
        ev.preventDefault();
        setPestanaEspacio('notas');
        setTimeout(() => inputNotaRef.current?.focus(), 40);
      } else if (ev.key.toLowerCase() === 'f' && nexo.vista === 'espacio' && nexo.proyectoActivo) {
        ev.preventDefault();
        setPestanaEspacio((p) => (p === 'archivos' ? 'notas' : 'archivos'));
      } else if (ev.key.toLowerCase() === 't') {
        ev.preventDefault();
        nexo.setVista('tickets');
      }
    };

    window.addEventListener('keydown', manejarTecla);
    return () => window.removeEventListener('keydown', manejarTecla);
  }, [nexo]);

  async function guardarProyecto(dto: CrearProyectoDto, idEditar?: number) {
    try {
      const resultado = idEditar
        ? await comandosDev.actualizarProyecto(idEditar, dto)
        : await comandosDev.crearProyecto(dto);
      await nexo.recargarProyectos();
      await nexo.recargarTablero();
      await nexo.abrirProyecto(resultado.id);
      nexo.notificar('exito', idEditar ? 'Proyecto actualizado.' : 'Proyecto creado.');
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
      throw err;
    }
  }

  async function eliminarProyecto(p: Proyecto) {
    try {
      await comandosDev.eliminarProyecto(p.id);
      const restantes = await nexo.recargarProyectos();
      await nexo.recargarTablero();
      if (restantes.length > 0) {
        await nexo.recargarProyectoActivo(restantes[0].id);
      } else {
        nexo.setProyectoActivo(null);
      }
      nexo.notificar('info', `Proyecto "${p.nombre}" eliminado.`);
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
    }
  }

  async function crearNotaProyecto(
    proyectoId: number,
    contenido: string,
    tipo: TipoNota,
    fechaLimite?: string | null
  ) {
    try {
      await comandosDev.crearNota(proyectoId, {
        contenido,
        tipo,
        fecha_limite: fechaLimite ?? null,
      });
      await nexo.recargarProyectos();
      await nexo.recargarTablero();
      if (nexo.proyectoActivo?.id === proyectoId) {
        await nexo.recargarProyectoActivo(proyectoId);
      }
      nexo.notificar('exito', 'Nota guardada.');
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
    }
  }

  async function alternarNota(nota: Nota) {
    try {
      await comandosDev.actualizarNota(nota.id, { completada: !nota.completada });
      if (nexo.proyectoActivo) await nexo.recargarProyectoActivo(nexo.proyectoActivo.id);
      await nexo.recargarProyectos();
      await nexo.recargarTablero();
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
    }
  }

  async function eliminarNota(id: number) {
    try {
      await comandosDev.eliminarNota(id);
      if (nexo.proyectoActivo) await nexo.recargarProyectoActivo(nexo.proyectoActivo.id);
      await nexo.recargarProyectos();
      await nexo.recargarTablero();
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
    }
  }

  async function publicarRelease(dto: CrearReleaseDto) {
    if (!nexo.proyectoActivo) return;
    try {
      const resp = await comandosDev.crearRelease(nexo.proyectoActivo.id, dto);
      await nexo.recargarProyectoActivo(nexo.proyectoActivo.id);
      await nexo.recargarProyectos();
      await nexo.recargarTablero();
      setClaveRefrescoHistorial((k) => k + 1);

      if (resp.resultado_git?.error) {
        nexo.notificar('info', `Release ${resp.version} creada. Git: ${resp.resultado_git.error}`);
      } else if (resp.resultado_git?.commiteado) {
        nexo.notificar(
          'exito',
          `Release ${resp.version} publicada (${resp.resultado_git.hash ?? 'commit listo'}).`
        );
      } else {
        nexo.notificar('exito', `Release ${resp.version} documentada.`);
      }
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
      throw err;
    }
  }

  async function guardarEventoCalendario(dto: CrearEventoCalendarioDto, idEditar?: number) {
    try {
      if (idEditar) {
        await comandosDev.actualizarEventoCalendario(idEditar, dto);
      } else {
        await comandosDev.crearEventoCalendario(dto);
      }
      await nexo.recargarCalendario();
      nexo.notificar('exito', idEditar ? 'Evento actualizado.' : 'Evento agregado a la agenda.');
    } catch (err) {
      nexo.notificar('error', extraerMensajeError(err));
      throw err;
    }
  }

  async function alternarEventoCalendario(ev: EventoCalendario) {
    await comandosDev.actualizarEventoCalendario(ev.id, { completado: !ev.completado });
    await nexo.recargarCalendario();
  }

  async function eliminarEventoCalendario(id: number) {
    await comandosDev.eliminarEventoCalendario(id);
    await nexo.recargarCalendario();
  }

  return (
    <div className="vidrio-marco flex h-screen flex-col overflow-hidden text-zinc-100">
      <BarraSuperior
        vista={nexo.vista}
        alCambiarVista={(v) => {
          if (v === 'espacio' && !nexo.proyectoActivo && nexo.proyectos[0]) {
            void nexo.abrirProyecto(nexo.proyectos[0].id);
          } else {
            nexo.setVista(v);
          }
        }}
        iconoDataUrl={nexo.iconoDataUrl}
        conexionVps={nexo.conexionVps}
        ticketsAbiertos={nexo.ticketsAbiertos}
        versionApp={actualizador.versionActual}
        hayActualizacion={Boolean(actualizador.info?.disponible)}
        buscandoActualizacion={actualizador.buscando}
        alBuscarActualizacion={() => void actualizador.buscarActualizacion(true)}
        alAbrirPaleta={() => setPaletaAbierta(true)}
        alAbrirAtajos={() => setAtajosAbiertos(true)}
        alAbrirAjustes={(tab = 'apariencia') => {
          setPestanaAjustes(tab);
          setAjustesAbiertos(true);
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

      {nexo.cargandoInicial ? (
        <div className="flex flex-1 items-center justify-center text-sm text-zinc-400">
          Iniciando Nexo...
        </div>
      ) : nexo.vista === 'inicio' ? (
        <TableroInicio
          tablero={nexo.tablero}
          proyectos={nexo.proyectos}
          eventos={nexo.eventosCalendario}
          widgets={nexo.ajustes.widgets_tablero}
          conexionVps={nexo.conexionVps}
          githubConfigurado={nexo.estadoAjustes.github_configurado}
          alGuardarWidgets={async (w) => {
            await nexo.guardarAjustes({ widgets_tablero: w });
          }}
          alAbrirProyecto={(id) => void nexo.abrirProyecto(id)}
          alAbrirBandeja={() => nexo.setVista('tickets')}
          alNuevoProyecto={() => {
            setProyectoEditar(null);
            setModalProyectoAbierto(true);
          }}
          alCrearNota={(pid, contenido, tipo) => crearNotaProyecto(pid, contenido, tipo)}
          alNuevoEvento={(fecha) => {
            setEventoEditar(null);
            setFechaEventoInicial(fecha);
            setModalEventoAbierto(true);
          }}
          alEditarEvento={(ev) => {
            setEventoEditar(ev);
            setFechaEventoInicial(undefined);
            setModalEventoAbierto(true);
          }}
          alAlternarEvento={(ev) => void alternarEventoCalendario(ev)}
          alEliminarEvento={(id) => void eliminarEventoCalendario(id)}
        />
      ) : nexo.vista === 'espacio' ? (
        <EspacioTrabajo
          proyectos={nexo.proyectos}
          proyectoActivo={nexo.proyectoActivo}
          ajustes={nexo.ajustes}
          pestanaCentro={pestanaEspacio}
          alCambiarPestanaCentro={setPestanaEspacio}
          claveRefrescoHistorial={claveRefrescoHistorial}
          inputNotaRef={inputNotaRef}
          alSeleccionarProyecto={(id) => void nexo.recargarProyectoActivo(id)}
          alNuevoProyecto={() => {
            setProyectoEditar(null);
            setModalProyectoAbierto(true);
          }}
          alEditarProyecto={(p) => {
            setProyectoEditar(p);
            setModalProyectoAbierto(true);
          }}
          alEliminarProyecto={eliminarProyecto}
          alDocumentarRelease={() => setModalReleaseAbierto(true)}
          alCrearNota={async (contenido, tipo, fechaLimite) => {
            if (nexo.proyectoActivo) {
              await crearNotaProyecto(nexo.proyectoActivo.id, contenido, tipo, fechaLimite);
            }
          }}
          alAlternarNota={alternarNota}
          alEliminarNota={eliminarNota}
          alActualizarAgenteProyecto={async (cambios) => {
            if (!nexo.proyectoActivo) return;
            await comandosDev.actualizarProyecto(nexo.proyectoActivo.id, cambios);
            await nexo.recargarProyectoActivo(nexo.proyectoActivo.id);
            nexo.notificar('exito', 'Asistente actualizado.');
          }}
          alNotificar={nexo.notificar}
        />
      ) : (
        <BandejaTickets
          tickets={nexo.tickets}
          desdeCache={nexo.ticketsDesdeCache}
          conexionVps={nexo.conexionVps}
          proyectos={nexo.proyectos}
          alRefrescar={nexo.recargarTickets}
          alAbrirConfigVps={() => {
            setPestanaAjustes('vps');
            setAjustesAbiertos(true);
          }}
          alNotificar={nexo.notificar}
        />
      )}

      <PaletaComandos
        abierto={paletaAbierta}
        proyectos={nexo.proyectos}
        alCerrar={() => setPaletaAbierta(false)}
        alAbrirProyecto={(id) => void nexo.abrirProyecto(id)}
        alNuevoProyecto={() => {
          setProyectoEditar(null);
          setModalProyectoAbierto(true);
        }}
        alNuevoEvento={() => {
          setEventoEditar(null);
          setFechaEventoInicial(undefined);
          setModalEventoAbierto(true);
        }}
        alIrATickets={() => nexo.setVista('tickets')}
      />

      <ModalAtajos abierto={atajosAbiertos} alCerrar={() => setAtajosAbiertos(false)} />

      <ModalProyecto
        abierto={modalProyectoAbierto}
        proyectoEditar={proyectoEditar}
        githubConfigurado={nexo.estadoAjustes.github_configurado}
        alCerrar={() => setModalProyectoAbierto(false)}
        alGuardar={guardarProyecto}
      />

      <ModalDocumentarRelease
        abierto={modalReleaseAbierto}
        proyecto={nexo.proyectoActivo}
        alCerrar={() => setModalReleaseAbierto(false)}
        alPublicar={publicarRelease}
      />

      <ModalEventoCalendario
        abierto={modalEventoAbierto}
        eventoInicial={eventoEditar}
        fechaPorDefecto={fechaEventoInicial}
        proyectos={nexo.proyectos}
        alCerrar={() => setModalEventoAbierto(false)}
        alGuardar={guardarEventoCalendario}
      />

      <ModalAjustes
        abierto={ajustesAbiertos}
        pestanaInicial={pestanaAjustes}
        estadoAjustes={nexo.estadoAjustes}
        conexionVps={nexo.conexionVps}
        alCerrar={() => setAjustesAbiertos(false)}
        alGuardarAjustes={nexo.guardarAjustes}
        alRecargarAjustes={nexo.recargarAjustes}
        alRecargarEstadoVps={nexo.recargarEstadoVps}
        alNotificar={nexo.notificar}
      />

      <NotificacionToast mensajes={nexo.toasts} alCerrar={nexo.cerrarToast} />
    </div>
  );
}
