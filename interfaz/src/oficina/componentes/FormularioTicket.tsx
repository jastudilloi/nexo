import { extraerMensajeError } from '@compartido/api/puente_tauri';
import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import {
  SelectorCapturas,
  type CapturaSeleccionada,
} from '@compartido/componentes/SelectorCapturas';
import type {
  AppProduccion,
  PrioridadTicket,
  TipoTicket,
  UsuarioPublico,
} from '@compartido/tipos/dominio';
import {
  ETIQUETA_PRIORIDAD_TICKET,
  ETIQUETA_TIPO_TICKET,
} from '@compartido/utilidades/formatos';
import { archivoADataUrl } from '@compartido/utilidades/temas';
import { comandosOficina } from '@oficina/servicios/comandos_oficina';
import { Send } from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';

interface PropsFormularioTicket {
  abierto: boolean;
  apps: AppProduccion[];
  appInicialClave: string;
  usuario: UsuarioPublico | null;
  alCerrar: () => void;
  alCreado: (ticketId: number, codigo: string) => Promise<void>;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

const TIPOS: TipoTicket[] = ['error', 'peticion', 'mejora', 'consulta'];
const PRIORIDADES: PrioridadTicket[] = ['baja', 'media', 'alta', 'urgente'];

export function FormularioTicket({
  abierto,
  apps,
  appInicialClave,
  usuario,
  alCerrar,
  alCreado,
  alNotificar,
}: PropsFormularioTicket) {
  const [appClave, setAppClave] = useState(appInicialClave);
  const [tipo, setTipo] = useState<TipoTicket>('error');
  const [prioridad, setPrioridad] = useState<PrioridadTicket>('media');
  const [titulo, setTitulo] = useState('');
  const [descripcion, setDescripcion] = useState('');
  const [reportadoPor, setReportadoPor] = useState(usuario?.nombre_mostrar ?? '');
  const [area, setArea] = useState(usuario?.area ?? '');
  const [capturas, setCapturas] = useState<CapturaSeleccionada[]>([]);
  const [enviando, setEnviando] = useState(false);

  useEffect(() => {
    if (!abierto) return;
    setAppClave(appInicialClave || apps[0]?.clave_sync || '');
    setTipo('error');
    setPrioridad('media');
    setTitulo('');
    setDescripcion('');
    setReportadoPor(usuario?.nombre_mostrar ?? '');
    setArea(usuario?.area ?? '');
    setCapturas([]);
  }, [abierto, appInicialClave, apps, usuario]);

  async function enviar(ev: FormEvent) {
    ev.preventDefault();
    if (!appClave || !titulo.trim() || !descripcion.trim() || enviando) return;
    setEnviando(true);
    try {
      const capturasSubida = await Promise.all(
        capturas.map(async (c) => ({
          nombre: c.nombre,
          tipo_mime: c.tipoMime,
          datos_base64: await archivoADataUrl(c.archivo),
        }))
      );

      const detalle = await comandosOficina.crearTicket(
        {
          app_clave_sync: appClave,
          titulo: titulo.trim(),
          descripcion: descripcion.trim(),
          tipo,
          prioridad,
          reportado_por: reportadoPor.trim() || usuario?.nombre_mostrar || 'Oficina',
          area_oficina: area.trim(),
        },
        capturasSubida
      );

      alCerrar();
      await alCreado(detalle.ticket.id, detalle.ticket.codigo);
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setEnviando(false);
    }
  }

  return (
    <ModalVidrio
      abierto={abierto}
      titulo="Nuevo ticket o petición"
      subtitulo="Reporta incidencias, solicita nuevas funciones o adjunta capturas de pantalla"
      anchoMaximo="max-w-2xl"
      alCerrar={alCerrar}
      pie={
        <>
          <button
            type="button"
            onClick={alCerrar}
            className="vidrio-pildora rounded-xl px-4 py-2 text-xs text-zinc-300"
          >
            Cancelar
          </button>
          <button
            type="submit"
            form="form-ticket-oficina"
            disabled={enviando || apps.length === 0 || !titulo.trim() || !descripcion.trim()}
            className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-medium"
          >
            <Send className="h-3.5 w-3.5" />
            {enviando ? 'Enviando ticket...' : 'Enviar ticket'}
          </button>
        </>
      }
    >
      <form id="form-ticket-oficina" onSubmit={enviar} className="space-y-4">
        <div>
          <label className="mb-1 block text-xs text-zinc-300">Aplicación en producción *</label>
          <select
            required
            value={appClave}
            onChange={(ev) => setAppClave(ev.target.value)}
            className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
          >
            {apps.length === 0 ? (
              <option value="">No hay aplicaciones disponibles</option>
            ) : (
              apps.map((a) => (
                <option key={a.clave_sync} value={a.clave_sync}>
                  {a.nombre} ({a.version})
                </option>
              ))
            )}
          </select>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Tipo de solicitud</label>
            <div className="grid grid-cols-2 gap-1.5">
              {TIPOS.map((t) => (
                <button
                  key={t}
                  type="button"
                  onClick={() => setTipo(t)}
                  className={`rounded-lg py-1.5 text-xs ${
                    tipo === t
                      ? 'nexo-pildora-activa font-medium text-white'
                      : 'vidrio-pildora text-zinc-300'
                  }`}
                >
                  {ETIQUETA_TIPO_TICKET[t]}
                </button>
              ))}
            </div>
          </div>

          <div>
            <label className="mb-1 block text-xs text-zinc-300">Prioridad</label>
            <div className="grid grid-cols-2 gap-1.5">
              {PRIORIDADES.map((p) => (
                <button
                  key={p}
                  type="button"
                  onClick={() => setPrioridad(p)}
                  className={`rounded-lg py-1.5 text-xs ${
                    prioridad === p
                      ? 'nexo-pildora-activa font-medium text-white'
                      : 'vidrio-pildora text-zinc-300'
                  }`}
                >
                  {ETIQUETA_PRIORIDAD_TICKET[p]}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div>
          <label className="mb-1 block text-xs text-zinc-300">Asunto / Título breve *</label>
          <input
            required
            minLength={3}
            maxLength={160}
            value={titulo}
            onChange={(ev) => setTitulo(ev.target.value)}
            placeholder="Ej. Error al exportar reporte mensual a Excel"
            className="vidrio-entrada w-full rounded-xl px-3 py-2 text-sm"
          />
        </div>

        <div>
          <label className="mb-1 block text-xs text-zinc-300">
            Descripción detallada (pasos para reproducir o qué necesitas) *
          </label>
          <textarea
            required
            minLength={5}
            maxLength={5000}
            rows={4}
            value={descripcion}
            onChange={(ev) => setDescripcion(ev.target.value)}
            placeholder="Describe qué estabas haciendo, qué ocurrió o qué mejora necesitas..."
            className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
          />
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Reportado por *</label>
            <input
              required
              value={reportadoPor}
              onChange={(ev) => setReportadoPor(ev.target.value)}
              placeholder="Tu nombre"
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            />
          </div>
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Área / Departamento</label>
            <input
              value={area}
              onChange={(ev) => setArea(ev.target.value)}
              placeholder="Ej. Administración"
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            />
          </div>
        </div>

        <div>
          <label className="mb-1.5 block text-xs text-zinc-300">Capturas de pantalla</label>
          <SelectorCapturas capturas={capturas} alCambiar={setCapturas} />
        </div>
      </form>
    </ModalVidrio>
  );
}
