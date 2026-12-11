//! Presets de temas Liquid Glass, editores IDE y agentes de IA.

import type { AgenteIa, AjustesNexo, WidgetTablero } from '@compartido/tipos/dominio';

export interface PresetTema {
  id: string;
  nombre: string;
  acento_rgb: string;
  acento_suave_rgb: string;
  tinte_rgb: string;
}

export interface PresetIde {
  id: string;
  etiqueta: string;
  comando: string;
}

export interface PresetAgenteIa {
  id: Exclude<AgenteIa, 'personalizado'>;
  etiqueta: string;
  url: string;
}

export const PRESETS_TEMA: PresetTema[] = [
  {
    id: 'carmesi',
    nombre: 'Nexo Carmesí',
    acento_rgb: '220, 38, 38',
    acento_suave_rgb: '244, 63, 94',
    tinte_rgb: '10, 6, 8',
  },
  {
    id: 'cyan',
    nombre: 'Liquid Cyan',
    acento_rgb: '6, 182, 212',
    acento_suave_rgb: '56, 189, 248',
    tinte_rgb: '5, 11, 16',
  },
  {
    id: 'esmeralda',
    nombre: 'Esmeralda',
    acento_rgb: '16, 185, 129',
    acento_suave_rgb: '52, 211, 153',
    tinte_rgb: '5, 13, 10',
  },
  {
    id: 'amatista',
    nombre: 'Amatista',
    acento_rgb: '139, 92, 246',
    acento_suave_rgb: '192, 132, 252',
    tinte_rgb: '10, 7, 16',
  },
  {
    id: 'ambar',
    nombre: 'Ámbar',
    acento_rgb: '245, 158, 11',
    acento_suave_rgb: '251, 191, 36',
    tinte_rgb: '13, 9, 5',
  },
];

export const PRESETS_IDE: PresetIde[] = [
  { id: 'antigravity', etiqueta: 'Antigravity', comando: 'antigravity' },
  { id: 'vscode', etiqueta: 'Visual Studio Code', comando: 'code' },
  { id: 'cursor', etiqueta: 'Cursor', comando: 'cursor' },
  { id: 'windsurf', etiqueta: 'Windsurf', comando: 'windsurf' },
  { id: 'zed', etiqueta: 'Zed', comando: 'zed' },
];

export const PRESETS_AGENTE_IA: PresetAgenteIa[] = [
  { id: 'gemini', etiqueta: 'Gemini', url: 'https://gemini.google.com/app' },
  { id: 'claude', etiqueta: 'Claude', url: 'https://claude.ai/new' },
  { id: 'chatgpt', etiqueta: 'ChatGPT', url: 'https://chat.openai.com/' },
  { id: 'cursor', etiqueta: 'Cursor Agent', url: 'https://cursor.com/agents' },
  { id: 'copilot', etiqueta: 'GitHub Copilot', url: 'https://github.com/copilot' },
];

export const WIDGETS_POR_DEFECTO: WidgetTablero[] = [
  { id: 'metricas', visible: true },
  { id: 'pulso', visible: true },
  { id: 'tickets_oficina', visible: true },
  { id: 'notas_antiguas', visible: true },
  { id: 'calendario', visible: true },
  { id: 'captura_rapida', visible: true },
  { id: 'ultimas_releases', visible: true },
  { id: 'repos_github', visible: false },
  { id: 'proyectos_recientes', visible: true },
];

export const AJUSTES_POR_DEFECTO: AjustesNexo = {
  idioma: 'es',
  acento_rgb: '220, 38, 38',
  acento_suave_rgb: '244, 63, 94',
  tinte_rgb: '10, 6, 8',
  opacidad_fondo: 0.52,
  ruta_icono_personalizado: '',
  agente_ia_por_defecto: 'gemini',
  nombre_agente_personalizado: '',
  url_agente_personalizado: '',
  comando_ide: 'antigravity',
  widgets_tablero: WIDGETS_POR_DEFECTO,
  vps: {
    url_servidor: '',
    habilitada: false,
    usuario_admin: '',
  },
};

function parsearRgb(rgb: string): [number, number, number] {
  const canales = rgb
    .split(',')
    .map((n) => Number(n.trim()))
    .filter((n) => Number.isFinite(n));
  if (canales.length !== 3) return [220, 38, 38];
  return [
    Math.max(0, Math.min(255, Math.round(canales[0]))),
    Math.max(0, Math.min(255, Math.round(canales[1]))),
    Math.max(0, Math.min(255, Math.round(canales[2]))),
  ];
}

function mezclarConBlanco(rgb: string, peso: number): string {
  const [r, g, b] = parsearRgb(rgb);
  const mezcla = (c: number) => Math.round(c + (255 - c) * peso);
  return `#${[mezcla(r), mezcla(g), mezcla(b)].map((c) => c.toString(16).padStart(2, '0')).join('')}`;
}

export function rgbAHex(rgb: string): string {
  const [r, g, b] = parsearRgb(rgb);
  return `#${[r, g, b].map((c) => c.toString(16).padStart(2, '0')).join('')}`;
}

export function hexAColoresTema(hex: string): {
  acento_rgb: string;
  acento_suave_rgb: string;
  tinte_rgb: string;
} {
  const limpio = hex.replace('#', '').trim();
  if (!/^[0-9a-fA-F]{6}$/.test(limpio)) {
    return {
      acento_rgb: AJUSTES_POR_DEFECTO.acento_rgb,
      acento_suave_rgb: AJUSTES_POR_DEFECTO.acento_suave_rgb,
      tinte_rgb: AJUSTES_POR_DEFECTO.tinte_rgb,
    };
  }
  const r = parseInt(limpio.slice(0, 2), 16);
  const g = parseInt(limpio.slice(2, 4), 16);
  const b = parseInt(limpio.slice(4, 6), 16);

  const suave = (c: number) => Math.min(255, Math.round(c + (255 - c) * 0.28));
  const tinte = (c: number) => Math.max(4, Math.min(18, Math.round(4 + (c / 255) * 10)));

  return {
    acento_rgb: `${r}, ${g}, ${b}`,
    acento_suave_rgb: `${suave(r)}, ${suave(g)}, ${suave(b)}`,
    tinte_rgb: `${tinte(r)}, ${tinte(g)}, ${tinte(b)}`,
  };
}

export function aplicarAjustesAlDom(ajustes: AjustesNexo): void {
  const raiz = document.documentElement;
  raiz.style.setProperty('--nexo-accent-rgb', ajustes.acento_rgb);
  raiz.style.setProperty('--nexo-accent-soft-rgb', ajustes.acento_suave_rgb);
  raiz.style.setProperty('--nexo-accent-light', mezclarConBlanco(ajustes.acento_rgb, 0.58));
  raiz.style.setProperty('--nexo-tint-rgb', ajustes.tinte_rgb);
  raiz.style.setProperty('--nexo-bg-opacity', String(ajustes.opacidad_fondo));
}

export function nombreVisibleIde(comandoIde?: string): string {
  const limpio = (comandoIde || 'antigravity').replace(/^"|"$/g, '').trim();
  if (!limpio) return 'Antigravity';
  const preset = PRESETS_IDE.find((p) => p.comando.toLowerCase() === limpio.toLowerCase());
  if (preset) return preset.etiqueta;
  return (limpio.split(/[\\/]/).pop() || limpio).replace(/\.exe$/i, '');
}

export function resolverAgenteIaEfectivo(
  agenteProyecto: string | undefined,
  ajustes: AjustesNexo
): { id: AgenteIa; nombre: string; url: string } {
  const limpio = (agenteProyecto || '').trim() as AgenteIa;
  const idEfectivo: AgenteIa = limpio || ajustes.agente_ia_por_defecto || 'gemini';

  if (idEfectivo === 'personalizado') {
    const nombre = ajustes.nombre_agente_personalizado.trim() || 'Agente IA';
    const rawUrl = ajustes.url_agente_personalizado.trim() || 'https://gemini.google.com/app';
    const url = /^https?:\/\//i.test(rawUrl) ? rawUrl : `https://${rawUrl}`;
    return { id: 'personalizado', nombre, url };
  }

  const preset = PRESETS_AGENTE_IA.find((p) => p.id === idEfectivo) || PRESETS_AGENTE_IA[0];
  return { id: preset.id, nombre: preset.etiqueta, url: preset.url };
}

export function archivoADataUrl(archivo: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const lector = new FileReader();
    lector.onload = () => resolve(String(lector.result || ''));
    lector.onerror = () => reject(new Error('No se pudo leer el archivo seleccionado.'));
    lector.readAsDataURL(archivo);
  });
}
