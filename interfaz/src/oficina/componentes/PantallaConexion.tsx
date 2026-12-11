import { extraerMensajeError } from '@compartido/api/puente_tauri';
import {
  comandosOficina,
  type ConfigOficina,
  type EstadoSesionOficina,
} from '@oficina/servicios/comandos_oficina';
import { KeyRound, Server, ShieldCheck, User } from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';

interface PropsPantallaConexion {
  config: ConfigOficina;
  alConectado: (sesion: EstadoSesionOficina) => Promise<void>;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

export function PantallaConexion({
  config,
  alConectado,
  alNotificar,
}: PropsPantallaConexion) {
  const [modo, setModo] = useState<'cuenta' | 'clave'>('cuenta');
  const [urlServidor, setUrlServidor] = useState(config.url_servidor);
  const [usuario, setUsuario] = useState(config.ultimo_usuario);
  const [contrasena, setContrasena] = useState('');
  const [claveOficina, setClaveOficina] = useState('');
  const [nombreMostrar, setNombreMostrar] = useState(config.ultimo_nombre);
  const [area, setArea] = useState(config.ultima_area);
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    if (config.url_servidor && !urlServidor) setUrlServidor(config.url_servidor);
    if (config.ultimo_usuario && !usuario) setUsuario(config.ultimo_usuario);
    if (config.ultimo_nombre && !nombreMostrar) setNombreMostrar(config.ultimo_nombre);
    if (config.ultima_area && !area) setArea(config.ultima_area);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [config]);

  async function probarConexion() {
    setOcupado(true);
    try {
      await comandosOficina.probarServidor(urlServidor);
      await comandosOficina.guardarUrlVps(urlServidor);
      alNotificar('exito', 'Conexión correcta con el servidor de la empresa.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupado(false);
    }
  }

  async function iniciarSesion(ev: FormEvent) {
    ev.preventDefault();
    setOcupado(true);
    try {
      const sesion =
        modo === 'cuenta'
          ? await comandosOficina.iniciarSesionCuenta(urlServidor, usuario, contrasena)
          : await comandosOficina.iniciarAccesoRapido(
              urlServidor,
              claveOficina,
              nombreMostrar,
              area
            );
      await alConectado(sesion);
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupado(false);
    }
  }

  return (
    <div className="vidrio-marco flex h-screen items-center justify-center overflow-y-auto p-6">
      <div className="vidrio-modal animar-entrada w-full max-w-md space-y-5 rounded-2xl p-6">
        <div className="flex items-center gap-3">
          <div className="nexo-btn-primario flex h-11 w-11 items-center justify-center rounded-2xl text-base font-bold">
            NO
          </div>
          <div>
            <h1 className="text-lg font-semibold text-zinc-100">Nexo Oficina</h1>
            <p className="text-xs text-zinc-400">
              Portal de aplicaciones en producción, peticiones y soporte interno
            </p>
          </div>
        </div>

        <form onSubmit={iniciarSesion} className="space-y-4">
          <div className="space-y-1.5">
            <label className="flex items-center gap-1.5 text-xs font-medium text-zinc-300">
              <Server className="nexo-acento-texto h-3.5 w-3.5" />
              Dirección del servidor (VPS)
            </label>
            <div className="flex gap-2">
              <input
                required
                value={urlServidor}
                onChange={(ev) => setUrlServidor(ev.target.value)}
                placeholder="https://nexo.miempresa.com"
                className="vidrio-entrada flex-1 rounded-xl px-3 py-2 text-xs"
              />
              <button
                type="button"
                disabled={ocupado || !urlServidor.trim()}
                onClick={probarConexion}
                className="vidrio-pildora shrink-0 rounded-xl px-3 py-2 text-xs text-zinc-200"
              >
                Probar
              </button>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-2">
            <button
              type="button"
              onClick={() => setModo('cuenta')}
              className={`inline-flex items-center justify-center gap-1.5 rounded-xl py-2 text-xs font-medium ${
                modo === 'cuenta'
                  ? 'nexo-pildora-activa text-white'
                  : 'vidrio-pildora text-zinc-300'
              }`}
            >
              <User className="h-3.5 w-3.5" />
              Mi cuenta
            </button>
            <button
              type="button"
              onClick={() => setModo('clave')}
              className={`inline-flex items-center justify-center gap-1.5 rounded-xl py-2 text-xs font-medium ${
                modo === 'clave'
                  ? 'nexo-pildora-activa text-white'
                  : 'vidrio-pildora text-zinc-300'
              }`}
            >
              <KeyRound className="h-3.5 w-3.5" />
              Clave de oficina
            </button>
          </div>

          {modo === 'cuenta' ? (
            <div className="space-y-3">
              <div>
                <label className="mb-1 block text-xs text-zinc-300">Usuario</label>
                <input
                  required
                  value={usuario}
                  onChange={(ev) => setUsuario(ev.target.value)}
                  placeholder="tu.usuario"
                  className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
                />
              </div>
              <div>
                <label className="mb-1 block text-xs text-zinc-300">Contraseña</label>
                <input
                  required
                  type="password"
                  value={contrasena}
                  onChange={(ev) => setContrasena(ev.target.value)}
                  placeholder="••••••••"
                  className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
                />
              </div>
            </div>
          ) : (
            <div className="space-y-3">
              <div>
                <label className="mb-1 block text-xs text-zinc-300">Clave de oficina</label>
                <input
                  required
                  type="password"
                  value={claveOficina}
                  onChange={(ev) => setClaveOficina(ev.target.value)}
                  placeholder="Clave proporcionada por sistemas"
                  className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
                />
              </div>
              <div className="grid grid-cols-2 gap-2.5">
                <div>
                  <label className="mb-1 block text-xs text-zinc-300">Tu nombre</label>
                  <input
                    required
                    value={nombreMostrar}
                    onChange={(ev) => setNombreMostrar(ev.target.value)}
                    placeholder="Ej. Laura"
                    className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
                  />
                </div>
                <div>
                  <label className="mb-1 block text-xs text-zinc-300">Área / Departamento</label>
                  <input
                    value={area}
                    onChange={(ev) => setArea(ev.target.value)}
                    placeholder="Ej. Contabilidad"
                    className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
                  />
                </div>
              </div>
            </div>
          )}

          <button
            type="submit"
            disabled={ocupado}
            className="nexo-btn-primario inline-flex w-full items-center justify-center gap-2 rounded-xl py-2.5 text-xs font-semibold"
          >
            <ShieldCheck className="h-4 w-4" />
            {ocupado ? 'Conectando...' : 'Ingresar a Nexo Oficina'}
          </button>
        </form>
      </div>
    </div>
  );
}
