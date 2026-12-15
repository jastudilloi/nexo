import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import { extraerMensajeError } from '@compartido/api/puente_tauri';
import type {
  AgenteIa,
  AjustesNexo,
  EstadoAjustes,
  EstadoConexionVps,
  UsuarioPublico,
} from '@compartido/tipos/dominio';
import {
  archivoADataUrl,
  hexAColoresTema,
  PRESETS_AGENTE_IA,
  PRESETS_IDE,
  PRESETS_TEMA,
  rgbAHex,
} from '@compartido/utilidades/temas';
import {
  comandosDev,
  type ActualizarAjustesPayload,
} from '@dev/servicios/comandos_dev';
import {
  KeyRound,
  Palette,
  RefreshCw,
  RotateCcw,
  Server,
  Upload,
  UserCheck,
  UserPlus,
  UserX,
} from 'lucide-react';
import { useEffect, useState, type ChangeEvent, type FormEvent } from 'react';

interface PropsModalAjustes {
  abierto: boolean;
  pestanaInicial: 'apariencia' | 'desarrollo' | 'vps';
  estadoAjustes: EstadoAjustes;
  conexionVps: EstadoConexionVps;
  alCerrar: () => void;
  alGuardarAjustes: (parcial: ActualizarAjustesPayload) => Promise<EstadoAjustes>;
  alRecargarAjustes: () => Promise<EstadoAjustes>;
  alRecargarEstadoVps: () => Promise<EstadoConexionVps>;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

export function ModalAjustes({
  abierto,
  pestanaInicial,
  estadoAjustes,
  conexionVps,
  alCerrar,
  alGuardarAjustes,
  alRecargarAjustes,
  alRecargarEstadoVps,
  alNotificar,
}: PropsModalAjustes) {
  const ajustes: AjustesNexo = estadoAjustes.ajustes;
  const [pestana, setPestana] = useState<'apariencia' | 'desarrollo' | 'vps'>(pestanaInicial);

  // Desarrollo e IA
  const [comandoIde, setComandoIde] = useState(ajustes.comando_ide);
  const [agenteDefecto, setAgenteDefecto] = useState<AgenteIa>(ajustes.agente_ia_por_defecto);
  const [nombreAgenteCustom, setNombreAgenteCustom] = useState(
    ajustes.nombre_agente_personalizado
  );
  const [urlAgenteCustom, setUrlAgenteCustom] = useState(ajustes.url_agente_personalizado);
  const [tokenGithub, setTokenGithub] = useState('');

  // VPS y Oficina
  const [urlVps, setUrlVps] = useState(ajustes.vps.url_servidor);
  const [usuarioAdmin, setUsuarioAdmin] = useState(ajustes.vps.usuario_admin || 'admin');
  const [contrasenaAdmin, setContrasenaAdmin] = useState('');
  const [urlPublicaVps, setUrlPublicaVps] = useState('');
  const [ocupadoVps, setOcupadoVps] = useState(false);

  // Usuarios de oficina
  const [usuariosOficina, setUsuariosOficina] = useState<UsuarioPublico[]>([]);
  const [nuevoUsuario, setNuevoUsuario] = useState('');
  const [nuevoNombre, setNuevoNombre] = useState('');
  const [nuevaArea, setNuevaArea] = useState('');
  const [nuevaContrasena, setNuevaContrasena] = useState('');

  useEffect(() => {
    if (!abierto) return;
    setPestana(pestanaInicial);
    setComandoIde(ajustes.comando_ide);
    setAgenteDefecto(ajustes.agente_ia_por_defecto);
    setNombreAgenteCustom(ajustes.nombre_agente_personalizado);
    setUrlAgenteCustom(ajustes.url_agente_personalizado);
    setUrlVps(conexionVps.url_servidor || ajustes.vps.url_servidor);
    setUsuarioAdmin(conexionVps.usuario || ajustes.vps.usuario_admin || 'admin');
  }, [abierto, ajustes, conexionVps, pestanaInicial]);

  useEffect(() => {
    if (abierto && pestana === 'vps' && conexionVps.conectada) {
      void cargarUsuariosOficina();
    }
  }, [abierto, conexionVps.conectada, pestana]);

  async function cargarUsuariosOficina() {
    try {
      const lista = await comandosDev.listarUsuariosOficina();
      setUsuariosOficina(lista);
    } catch {
      setUsuariosOficina([]);
    }
  }

  async function subirIcono(ev: ChangeEvent<HTMLInputElement>) {
    const file = ev.target.files?.[0];
    ev.target.value = '';
    if (!file) return;
    try {
      const dataUrl = await archivoADataUrl(file);
      await comandosDev.guardarIconoPersonalizado(file.name, dataUrl);
      await alRecargarAjustes();
      alNotificar('exito', 'Ícono personalizado aplicado.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    }
  }

  async function guardarDesarrollo() {
    try {
      await alGuardarAjustes({
        comando_ide: comandoIde,
        agente_ia_por_defecto: agenteDefecto,
        nombre_agente_personalizado: nombreAgenteCustom,
        url_agente_personalizado: urlAgenteCustom,
      });
      if (tokenGithub.trim()) {
        await comandosDev.guardarTokenGithub(tokenGithub.trim());
        setTokenGithub('');
        await alRecargarAjustes();
      }
      alNotificar('exito', 'Configuración de desarrollo guardada localmente.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    }
  }

  async function probarVps() {
    setOcupadoVps(true);
    try {
      await comandosDev.probarConexionVps(urlVps);
      alNotificar('exito', 'El servidor VPS respondió correctamente.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupadoVps(false);
    }
  }

  async function conectarVps(ev: FormEvent) {
    ev.preventDefault();
    setOcupadoVps(true);
    try {
      await comandosDev.iniciarSesionVps(urlVps, usuarioAdmin, contrasenaAdmin);
      setContrasenaAdmin('');
      await alRecargarEstadoVps();
      await alRecargarAjustes();
      await cargarUsuariosOficina();
      alNotificar('exito', 'Conectado a la VPS y sincronizado.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupadoVps(false);
    }
  }

  async function desconectarVps() {
    await comandosDev.cerrarSesionVps();
    await alRecargarEstadoVps();
    setUsuariosOficina([]);
    alNotificar('info', 'Sesión VPS cerrada. Modo offline activo.');
  }

  async function sincronizarAhora() {
    setOcupadoVps(true);
    try {
      const res = await comandosDev.sincronizarAppsVps();
      alNotificar(
        res.errores.length > 0 ? 'info' : 'exito',
        `Sincronización: ${res.sincronizados} activas, ${res.desactivados} retiradas.`
      );
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupadoVps(false);
    }
  }

  async function crearUsuario(ev: FormEvent) {
    ev.preventDefault();
    try {
      await comandosDev.crearUsuarioOficina({
        usuario: nuevoUsuario,
        nombre_mostrar: nuevoNombre,
        area: nuevaArea,
        contrasena: nuevaContrasena,
      });
      setNuevoUsuario('');
      setNuevoNombre('');
      setNuevaArea('');
      setNuevaContrasena('');
      await cargarUsuariosOficina();
      alNotificar('exito', 'Usuario de oficina creado en la VPS.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    }
  }

  async function alternarUsuarioActivo(u: UsuarioPublico) {
    try {
      await comandosDev.actualizarUsuarioOficina(u.id, { activo: !u.activo });
      await cargarUsuariosOficina();
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    }
  }

  return (
    <ModalVidrio
      abierto={abierto}
      titulo="Ajustes de Nexo"
      subtitulo="Personalización visual, herramientas locales y conexión con la VPS de oficina"
      anchoMaximo="max-w-3xl"
      alCerrar={alCerrar}
    >
      <div className="space-y-5">
        <div className="flex flex-wrap gap-2 border-b border-white/10 pb-3">
          <button
            type="button"
            onClick={() => setPestana('apariencia')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              pestana === 'apariencia'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <Palette className="h-3.5 w-3.5" />
            Apariencia Liquid Glass
          </button>
          <button
            type="button"
            onClick={() => setPestana('desarrollo')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              pestana === 'desarrollo'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <KeyRound className="h-3.5 w-3.5" />
            IDE, IA y GitHub
          </button>
          <button
            type="button"
            onClick={() => setPestana('vps')}
            className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
              pestana === 'vps'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            }`}
          >
            <Server className="h-3.5 w-3.5" />
            VPS y Oficina
          </button>
        </div>

        {pestana === 'apariencia' && (
          <div className="space-y-4">
            <div>
              <label className="mb-2 block text-xs font-medium text-zinc-300">
                Temas predefinidos
              </label>
              <div className="grid grid-cols-2 gap-2 sm:grid-cols-5">
                {PRESETS_TEMA.map((preset) => {
                  const activo = preset.acento_rgb === ajustes.acento_rgb;
                  return (
                    <button
                      key={preset.id}
                      type="button"
                      onClick={() =>
                        void alGuardarAjustes({
                          acento_rgb: preset.acento_rgb,
                          acento_suave_rgb: preset.acento_suave_rgb,
                          tinte_rgb: preset.tinte_rgb,
                        })
                      }
                      className={`flex items-center gap-2 rounded-xl px-3 py-2 text-xs ${
                        activo ? 'nexo-pildora-activa text-white' : 'vidrio-pildora text-zinc-300'
                      }`}
                    >
                      <span
                        className="h-3.5 w-3.5 shrink-0 rounded-full border border-white/30"
                        style={{ backgroundColor: `rgb(${preset.acento_rgb})` }}
                      />
                      <span className="truncate">{preset.nombre}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="grid gap-4 sm:grid-cols-2">
              <div className="vidrio-interno rounded-xl p-3.5">
                <label className="mb-2 block text-xs font-medium text-zinc-300">
                  Color de acento personalizado
                </label>
                <div className="flex items-center gap-3">
                  <input
                    type="color"
                    value={rgbAHex(ajustes.acento_rgb)}
                    onChange={(ev) => void alGuardarAjustes(hexAColoresTema(ev.target.value))}
                    className="h-9 w-12 cursor-pointer rounded-lg border border-white/15 bg-transparent"
                  />
                  <span className="font-mono text-xs text-zinc-300">
                    {rgbAHex(ajustes.acento_rgb)}
                  </span>
                </div>
              </div>

              <div className="vidrio-interno rounded-xl p-3.5">
                <div className="mb-2 flex items-center justify-between text-xs">
                  <span className="font-medium text-zinc-300">Opacidad del cristal</span>
                  <span className="font-mono text-zinc-400">
                    {Math.round(ajustes.opacidad_fondo * 100)}%
                  </span>
                </div>
                <input
                  type="range"
                  min={0.2}
                  max={0.9}
                  step={0.02}
                  value={ajustes.opacidad_fondo}
                  onChange={(ev) =>
                    void alGuardarAjustes({ opacidad_fondo: Number(ev.target.value) })
                  }
                  className="nexo-rango w-full"
                />
              </div>
            </div>

            <div className="vidrio-interno flex flex-wrap items-center justify-between gap-3 rounded-xl p-3.5">
              <div>
                <p className="text-xs font-medium text-zinc-200">Ícono personalizado de ventana</p>
                <p className="text-[11px] text-zinc-400">
                  Acepta PNG, JPG, WEBP o ICO (máx. 8 MB)
                </p>
              </div>
              <div className="flex items-center gap-2">
                <label className="vidrio-pildora inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-200">
                  <Upload className="h-3.5 w-3.5" />
                  Subir imagen
                  <input
                    type="file"
                    accept=".png,.jpg,.jpeg,.webp,.ico"
                    className="hidden"
                    onChange={subirIcono}
                  />
                </label>
                <button
                  type="button"
                  onClick={async () => {
                    await comandosDev.restablecerAjustes();
                    await alRecargarAjustes();
                    alNotificar('info', 'Apariencia restablecida.');
                  }}
                  className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-300"
                >
                  <RotateCcw className="h-3.5 w-3.5" />
                  Restablecer
                </button>
              </div>
            </div>
          </div>
        )}

        {pestana === 'desarrollo' && (
          <div className="space-y-4">
            <div className="vidrio-interno space-y-3 rounded-xl p-4">
              <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
                Editor de código (IDE)
              </h3>
              <div className="flex flex-wrap gap-1.5">
                {PRESETS_IDE.map((p) => (
                  <button
                    key={p.id}
                    type="button"
                    onClick={() => setComandoIde(p.comando)}
                    className={`rounded-lg px-2.5 py-1 text-xs ${
                      comandoIde === p.comando
                        ? 'nexo-pildora-activa text-white'
                        : 'vidrio-pildora text-zinc-300'
                    }`}
                  >
                    {p.etiqueta}
                  </button>
                ))}
              </div>
              <input
                value={comandoIde}
                onChange={(ev) => setComandoIde(ev.target.value)}
                placeholder="Comando CLI o ruta del ejecutable (ej. code, antigravity)"
                className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
              />
            </div>

            <div className="vidrio-interno space-y-3 rounded-xl p-4">
              <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
                Agente de IA predeterminado
              </h3>
              <div className="flex flex-wrap gap-1.5">
                {PRESETS_AGENTE_IA.map((a) => (
                  <button
                    key={a.id}
                    type="button"
                    onClick={() => setAgenteDefecto(a.id)}
                    className={`rounded-lg px-2.5 py-1 text-xs ${
                      agenteDefecto === a.id
                        ? 'nexo-pildora-activa text-white'
                        : 'vidrio-pildora text-zinc-300'
                    }`}
                  >
                    {a.etiqueta}
                  </button>
                ))}
                <button
                  type="button"
                  onClick={() => setAgenteDefecto('personalizado')}
                  className={`rounded-lg px-2.5 py-1 text-xs ${
                    agenteDefecto === 'personalizado'
                      ? 'nexo-pildora-activa text-white'
                      : 'vidrio-pildora text-zinc-300'
                  }`}
                >
                  Personalizado
                </button>
              </div>
              {agenteDefecto === 'personalizado' && (
                <div className="grid gap-2 sm:grid-cols-2">
                  <input
                    value={nombreAgenteCustom}
                    onChange={(ev) => setNombreAgenteCustom(ev.target.value)}
                    placeholder="Nombre del agente"
                    className="vidrio-entrada rounded-xl px-3 py-2 text-xs"
                  />
                  <input
                    value={urlAgenteCustom}
                    onChange={(ev) => setUrlAgenteCustom(ev.target.value)}
                    placeholder="https://..."
                    className="vidrio-entrada rounded-xl px-3 py-2 text-xs"
                  />
                </div>
              )}
            </div>

            <div className="vidrio-interno space-y-2.5 rounded-xl p-4">
              <div className="flex items-center justify-between">
                <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
                  GitHub Personal Access Token (solo local)
                </h3>
                <span
                  className={`text-[11px] font-medium ${
                    estadoAjustes.github_configurado ? 'text-emerald-300' : 'text-zinc-400'
                  }`}
                >
                  {estadoAjustes.github_configurado ? 'Token configurado' : 'Sin configurar'}
                </span>
              </div>
              <input
                type="password"
                value={tokenGithub}
                onChange={(ev) => setTokenGithub(ev.target.value)}
                placeholder="ghp_... (déjalo vacío para conservar el actual)"
                className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
              />
              <p className="text-[11px] text-zinc-400">
                Nunca se envía a la VPS ni a la oficina. Se usa para explorar repos privados y crear
                GitHub Issues desde tickets en 1 clic.
              </p>
            </div>

            <div className="flex justify-end">
              <button
                type="button"
                onClick={guardarDesarrollo}
                className="nexo-btn-primario rounded-xl px-4 py-2 text-xs font-medium"
              >
                Guardar configuración local
              </button>
            </div>
          </div>
        )}

        {pestana === 'vps' && (
          <div className="space-y-4">
            <form onSubmit={conectarVps} className="vidrio-interno space-y-3 rounded-xl p-4">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="text-sm font-semibold text-zinc-100">Conexión con VPS</h3>
                  <p className="text-[11px] text-zinc-400">{conexionVps.mensaje}</p>
                </div>
                {conexionVps.conectada && (
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      disabled={ocupadoVps}
                      onClick={sincronizarAhora}
                      className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-200"
                    >
                      <RefreshCw className="h-3.5 w-3.5" />
                      Sincronizar apps
                    </button>
                    <button
                      type="button"
                      onClick={desconectarVps}
                      className="vidrio-pildora rounded-xl px-3 py-1.5 text-xs text-red-300"
                    >
                      Desconectar
                    </button>
                  </div>
                )}
              </div>

              <div className="grid gap-2.5 sm:grid-cols-3">
                <input
                  value={urlVps}
                  onChange={(ev) => setUrlVps(ev.target.value)}
                  placeholder="https://nexo.miempresa.com"
                  className="vidrio-entrada rounded-xl px-3 py-2 text-xs sm:col-span-2"
                />
                <button
                  type="button"
                  disabled={ocupadoVps}
                  onClick={probarVps}
                  className="vidrio-pildora rounded-xl px-3 py-2 text-xs text-zinc-200"
                >
                  Probar salud
                </button>
              </div>

              <div className="grid gap-2.5 sm:grid-cols-3">
                <input
                  value={usuarioAdmin}
                  onChange={(ev) => setUsuarioAdmin(ev.target.value)}
                  placeholder="Usuario admin"
                  className="vidrio-entrada rounded-xl px-3 py-2 text-xs"
                />
                <input
                  type="password"
                  value={contrasenaAdmin}
                  onChange={(ev) => setContrasenaAdmin(ev.target.value)}
                  placeholder="Contraseña admin"
                  className="vidrio-entrada rounded-xl px-3 py-2 text-xs"
                />
                <button
                  type="submit"
                  disabled={ocupadoVps || !urlVps.trim() || !contrasenaAdmin}
                  className="nexo-btn-primario rounded-xl px-3 py-2 text-xs font-medium"
                >
                  {ocupadoVps ? 'Conectando...' : 'Conectar a VPS'}
                </button>
              </div>
            </form>

            <div className="vidrio-interno space-y-2 rounded-xl p-4">
              <label className="block text-xs font-medium text-zinc-300">
                URL pública de la VPS para incrustar capturas en GitHub Issues (opcional)
              </label>
              <div className="flex gap-2">
                <input
                  value={urlPublicaVps}
                  onChange={(ev) => setUrlPublicaVps(ev.target.value)}
                  placeholder="https://nexo.miempresa.com (requiere NEXO_ADJUNTOS_PUBLICOS=true)"
                  className="vidrio-entrada flex-1 rounded-xl px-3 py-2 text-xs"
                />
                <button
                  type="button"
                  onClick={async () => {
                    await comandosDev.guardarUrlPublicaVps(urlPublicaVps);
                    alNotificar('exito', 'URL pública para GitHub Issues actualizada.');
                  }}
                  className="vidrio-pildora rounded-xl px-3 py-2 text-xs text-zinc-200"
                >
                  Guardar
                </button>
              </div>
            </div>

            {conexionVps.conectada && (
              <div className="vidrio-interno space-y-3 rounded-xl p-4">
                <div className="flex items-center gap-2">
                  <UserPlus className="nexo-acento-texto h-4 w-4" />
                  <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-300">
                    Usuarios de oficina ({usuariosOficina.length})
                  </h3>
                </div>

                <form onSubmit={crearUsuario} className="grid gap-2 sm:grid-cols-4">
                  <input
                    required
                    value={nuevoUsuario}
                    onChange={(ev) => setNuevoUsuario(ev.target.value)}
                    placeholder="usuario"
                    className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs"
                  />
                  <input
                    required
                    value={nuevoNombre}
                    onChange={(ev) => setNuevoNombre(ev.target.value)}
                    placeholder="Nombre visible"
                    className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs"
                  />
                  <input
                    value={nuevaArea}
                    onChange={(ev) => setNuevaArea(ev.target.value)}
                    placeholder="Área (ej. Ventas)"
                    className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs"
                  />
                  <div className="flex gap-1.5">
                    <input
                      required
                      minLength={8}
                      type="password"
                      value={nuevaContrasena}
                      onChange={(ev) => setNuevaContrasena(ev.target.value)}
                      placeholder="Clave (mín. 8)"
                      className="vidrio-entrada w-full rounded-xl px-2.5 py-1.5 text-xs"
                    />
                    <button
                      type="submit"
                      className="nexo-btn-primario shrink-0 rounded-xl px-3 py-1.5 text-xs font-medium"
                    >
                      Crear
                    </button>
                  </div>
                </form>

                {usuariosOficina.length > 0 && (
                  <div className="max-h-36 space-y-1.5 overflow-y-auto pr-1">
                    {usuariosOficina.map((u) => (
                      <div
                        key={u.id}
                        className="flex items-center justify-between rounded-xl border border-white/8 bg-black/25 px-3 py-2 text-xs"
                      >
                        <div>
                          <span className="font-medium text-zinc-100">{u.nombre_mostrar}</span>
                          <span className="ml-2 text-zinc-400">@{u.usuario}</span>
                          {u.area && <span className="ml-2 text-zinc-500">· {u.area}</span>}
                        </div>
                        <button
                          type="button"
                          onClick={() => alternarUsuarioActivo(u)}
                          className={`inline-flex items-center gap-1 rounded-lg px-2 py-1 text-[11px] ${
                            u.activo
                              ? 'bg-emerald-500/15 text-emerald-300'
                              : 'bg-red-500/15 text-red-300'
                          }`}
                        >
                          {u.activo ? (
                            <>
                              <UserCheck className="h-3 w-3" /> Activo
                            </>
                          ) : (
                            <>
                              <UserX className="h-3 w-3" /> Desactivado
                            </>
                          )}
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </div>
    </ModalVidrio>
  );
}
