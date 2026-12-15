//! Pruebas unitarias y de integración local para servicios y BD SQLite de `nexo-dev`.

use nexo_compartido::calendario::{CategoriaEvento, CrearEventoCalendarioDto};
use nexo_compartido::errores::ErrorDominio;
use nexo_compartido::nota::{CrearNotaDto, TipoNota};
use nexo_compartido::proyecto::{AmbitoProyecto, CrearProyectoDto, EstadoProyecto};
use nexo_compartido::release::CrearReleaseDto;
use nexo_compartido::ticket::{
    AdjuntoTicket, ComentarioTicket, DetalleTicket, EstadoTicket, FiltrosTickets, PrioridadTicket,
    Ticket, TipoTicket,
};
use nexo_dev_lib::bd::{ajustes, cache_tickets, calendario, notas, proyectos, releases, tablero};
use nexo_dev_lib::estado::inicializar_estado_en_ruta;
use nexo_dev_lib::servicios::{archivos_locales, git_local, grafo};
use std::fs;
use std::process::Command;
use tempfile::TempDir;

#[tokio::test]
async fn bd_local_proyectos_notas_releases_tablero_y_cache_offline() {
    let dir = TempDir::new().expect("crear dir temporal");
    let estado = inicializar_estado_en_ruta(dir.path())
        .await
        .expect("inicializar estado local");

    // 1. Proyecto personal vs proyecto de oficina publicado en producción
    let personal = proyectos::crear_proyecto(
        &estado.bd,
        &CrearProyectoDto {
            nombre: "Script Personal".into(),
            descripcion: "Herramienta privada".into(),
            version: "v0.1.0".into(),
            estado: EstadoProyecto::Pruebas,
            ambito: AmbitoProyecto::Personal,
            publicar_en_oficina: false,
            url_produccion: String::new(),
            ruta_local: String::new(),
            repositorio_github: String::new(),
            url_notebook_ia: String::new(),
            agente_ia: "gemini".into(),
            fecha_limite: Some("2026-12-20".into()),
        },
    )
    .await
    .unwrap();
    assert!(!personal.es_publicable_en_oficina());

    let oficina = proyectos::crear_proyecto(
        &estado.bd,
        &CrearProyectoDto {
            nombre: "Portal Facturación".into(),
            descripcion: "Sistema productivo".into(),
            version: "v1.0.0".into(),
            estado: EstadoProyecto::Produccion,
            ambito: AmbitoProyecto::Oficina,
            publicar_en_oficina: true,
            url_produccion: "https://facturas.empresa.com".into(),
            ruta_local: String::new(),
            repositorio_github: "empresa/portal-facturacion".into(),
            url_notebook_ia: String::new(),
            agente_ia: "claude".into(),
            fecha_limite: None,
        },
    )
    .await
    .unwrap();
    assert!(oficina.es_publicable_en_oficina());
    assert!(oficina.pendiente_sync);

    // 2. Notas tipadas + release agrupando completadas
    let nota1 = notas::crear_nota(
        &estado.bd,
        oficina.id,
        &CrearNotaDto {
            contenido: "Corregir exportación PDF".into(),
            tipo: TipoNota::Error,
            fecha_limite: None,
            ticket_remoto_id: None,
        },
    )
    .await
    .unwrap();
    let _nota2 = notas::crear_nota(
        &estado.bd,
        oficina.id,
        &CrearNotaDto {
            contenido: "Agregar filtro por fecha".into(),
            tipo: TipoNota::Mejora,
            fecha_limite: Some("2026-12-22".into()),
            ticket_remoto_id: None,
        },
    )
    .await
    .unwrap();

    notas::actualizar_nota(
        &estado.bd,
        nota1.id,
        &nexo_compartido::nota::ActualizarNotaDto {
            completada: Some(true),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let rel = releases::crear_release_transaccion(
        &estado.bd,
        oficina.id,
        &CrearReleaseDto {
            version: "v1.0.1".into(),
            titulo: "fix(pdf): corregir exportación".into(),
            resumen: "Arreglo menor en generación PDF.".into(),
            hacer_commit: false,
            hacer_push: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(rel.version, "v1.0.1");
    assert_eq!(rel.notas.len(), 1);
    assert_eq!(rel.notas[0].id, nota1.id);

    // 3. Eventos de calendario
    let evento = calendario::crear_evento(
        &estado.bd,
        &CrearEventoCalendarioDto {
            titulo: "Despliegue en VPS".into(),
            fecha_evento: "2026-12-25".into(),
            categoria: CategoriaEvento::Entrega,
            color: String::new(),
            notas: "Revisar backup SQLite antes".into(),
            proyecto_id: Some(oficina.id),
            completado: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(evento.color, "#f59e0b");

    // 4. Caché offline de tickets y resumen en tablero
    let ticket_mock = DetalleTicket {
        ticket: Ticket {
            id: 15,
            codigo: "TK-0015".into(),
            app_clave_sync: oficina.clave_sync.clone(),
            app_nombre: oficina.nombre.clone(),
            app_version: "v1.0.1".into(),
            repositorio_github: oficina.repositorio_github.clone(),
            titulo: "Error de impresión".into(),
            descripcion: "No imprime el pie de página.".into(),
            tipo: TipoTicket::Error,
            prioridad: PrioridadTicket::Alta,
            estado: EstadoTicket::Nuevo,
            reportado_por: "Elena".into(),
            area_oficina: "Caja".into(),
            github_issue_numero: None,
            github_issue_url: None,
            cantidad_adjuntos: 1,
            creado_en: "2026-12-11T10:00:00Z".into(),
            actualizado_en: "2026-12-11T10:00:00Z".into(),
        },
        adjuntos: vec![AdjuntoTicket {
            id: 1,
            ticket_id: 15,
            token_acceso: "tok-1".into(),
            nombre_original: "captura.png".into(),
            tipo_mime: "image/png".into(),
            tamano_bytes: 512,
            creado_en: "2026-12-11T10:00:00Z".into(),
        }],
        comentarios: vec![ComentarioTicket {
            id: 1,
            ticket_id: 15,
            autor_nombre: "Elena".into(),
            autor_rol: "oficina".into(),
            mensaje: "Adjunto captura del ticket.".into(),
            creado_en: "2026-12-11T10:01:00Z".into(),
        }],
    };
    cache_tickets::guardar_detalle_ticket(&estado.bd, &ticket_mock)
        .await
        .unwrap();

    let cacheados = cache_tickets::listar_tickets_cache(
        &estado.bd,
        &FiltrosTickets {
            estado: Some(EstadoTicket::Nuevo),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(cacheados.len(), 1);
    assert_eq!(cacheados[0].codigo, "TK-0015");

    let datos_tablero = tablero::obtener_datos_tablero(&estado.bd).await.unwrap();
    assert_eq!(datos_tablero.estadisticas.total_proyectos, 2);
    assert_eq!(datos_tablero.estadisticas.total_notas, 2);
    assert_eq!(datos_tablero.estadisticas.notas_completadas, 1);
    assert_eq!(datos_tablero.resumen_tickets.nuevos, 1);
    assert_eq!(datos_tablero.resumen_tickets.total_abiertos, 1);
}

#[test]
fn archivos_locales_ignora_carpetas_detecta_binario_y_bloquea_traversal() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::create_dir_all(dir.path().join("node_modules/paquete")).unwrap();
    fs::write(dir.path().join("src/main.ts"), "console.log('hola');").unwrap();
    fs::write(dir.path().join("node_modules/paquete/index.js"), "ignored").unwrap();
    fs::write(dir.path().join("logo.bin"), [0u8, 159, 146, 150]).unwrap();

    let arbol = archivos_locales::construir_arbol_local(dir.path()).unwrap();
    assert!(!arbol.iter().any(|n| n.nombre == "node_modules"));
    assert_eq!(arbol[0].nombre, "src");
    assert_eq!(arbol[0].tipo, "carpeta");

    let texto = archivos_locales::leer_archivo_local_seguro(dir.path(), "src/main.ts").unwrap();
    assert!(!texto.binario);
    assert!(texto.contenido.contains("hola"));

    let binario = archivos_locales::leer_archivo_local_seguro(dir.path(), "logo.bin").unwrap();
    assert!(binario.binario);

    let traversal = archivos_locales::leer_archivo_local_seguro(dir.path(), "../../secreto.txt");
    assert!(matches!(traversal, Err(ErrorDominio::Prohibido(_))));
}

#[test]
fn grafo_resuelve_imports_ts_y_rust() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("src/index.ts"),
        "import { saludar } from './util';\nsaludar();\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("src/util.ts"),
        "export function saludar() { return 'ok'; }\n",
    )
    .unwrap();
    fs::write(dir.path().join("src/lib.rs"), "pub mod nucleo;\n").unwrap();
    fs::write(dir.path().join("src/nucleo.rs"), "pub fn listo() {}\n").unwrap();

    let grafo_res = grafo::construir_grafo_dependencias(dir.path()).unwrap();
    assert!(grafo_res.configurado);
    assert_eq!(grafo_res.nodos.len(), 4);
    assert!(grafo_res
        .enlaces
        .iter()
        .any(|e| e.origen == "src/index.ts" && e.destino == "src/util.ts"));
    assert!(grafo_res
        .enlaces
        .iter()
        .any(|e| e.origen == "src/lib.rs" && e.destino == "src/nucleo.rs"));
}

#[test]
fn git_local_estado_commit_y_log() {
    let dir = TempDir::new().unwrap();
    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(dir.path())
            .args(args)
            .output()
            .expect("ejecutar git");
        assert!(
            out.status.success(),
            "git {:?} falló: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };

    run_git(&["init", "-b", "main"]);
    run_git(&["config", "user.name", "Prueba Nexo"]);
    run_git(&["config", "user.email", "prueba@nexo.local"]);

    fs::write(dir.path().join("README.md"), "# Proyecto Prueba\n").unwrap();
    let estado = git_local::obtener_estado_git(dir.path());
    assert!(estado.es_repositorio);
    assert_eq!(estado.archivos_modificados, 1);

    let res_commit = git_local::commitear_y_pushear_local(
        dir.path(),
        "chore(inicio): primer commit de prueba",
        false,
    );
    assert!(res_commit.commiteado);
    assert!(res_commit.hash.is_some());

    let commits = git_local::obtener_commits_locales(dir.path(), 5);
    assert_eq!(commits.len(), 1);
    assert_eq!(commits[0].mensaje, "chore(inicio): primer commit de prueba");
}

#[tokio::test]
async fn migracion_token_github_desde_sqlite_e_icono_magic_bytes() {
    let dir = TempDir::new().expect("crear dir temporal");
    let estado = inicializar_estado_en_ruta(dir.path())
        .await
        .expect("inicializar estado local");

    let servicio_prueba = format!("NexoDesktopTest-{}", std::process::id());
    std::env::set_var("NEXO_KEYRING_SERVICIO", &servicio_prueba);

    // 1. Insertar token legado en SQLite en texto plano y verificar migración + borrado
    sqlx::query(
        "INSERT INTO ajustes (clave, valor, actualizado_en) VALUES ('github_token_local', 'ghp_token_legado_prueba', '2026-12-15T12:00:00Z')",
    )
    .execute(&estado.bd)
    .await
    .unwrap();

    let token_migrado = ajustes::obtener_token_github(&estado.bd).await.unwrap();
    assert_eq!(token_migrado.as_deref(), Some("ghp_token_legado_prueba"));

    let filas_texto_plano: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM ajustes WHERE clave = 'github_token_local'")
            .fetch_one(&estado.bd)
            .await
            .unwrap();
    assert_eq!(filas_texto_plano, 0);

    #[cfg(target_os = "windows")]
    {
        let token_desde_keyring = ajustes::obtener_token_github(&estado.bd).await.unwrap();
        assert_eq!(
            token_desde_keyring.as_deref(),
            Some("ghp_token_legado_prueba")
        );
    }

    // Limpiar credencial de prueba en Windows Credential Manager
    let guardado = ajustes::guardar_token_github(&estado.bd, "").await.unwrap();
    assert!(!guardado);
    std::env::remove_var("NEXO_KEYRING_SERVICIO");

    // 2. Rechazar ícono personalizado con magic bytes inválidos
    let err_icono = ajustes::guardar_icono_personalizado(
        &estado.bd,
        dir.path(),
        "falso.png",
        "data:image/png;base64,dGV4dG8tbm8tdmFsaWRv",
    )
    .await
    .unwrap_err();
    assert!(matches!(err_icono, ErrorDominio::Validacion(_)));
}
