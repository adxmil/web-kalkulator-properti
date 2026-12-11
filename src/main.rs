mod cost_approach;

use actix_cors::Cors;
use actix_files::NamedFile;
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
struct RequestPayload {
    fob_idr: f64,
    nama_aset: String,
    merek: String,
    negara_asal: String,
    harga_akuisisi: f64,
    tanggal_akuisisi: String,
    kurs_historis: f64,
    kurs_saat_ini: f64,
    indeks_historis: f64,
    indeks_saat_ini: f64,
    kirim_lokal_dan_handling: f64,
    pondasi_dan_instalasi: f64,
    overhead_idc_ei: f64,
    umur_efektif_bulan: f64,
    total_umur_bulan: f64,
    keusangan_fungsional: f64,
    keusangan_ekonomis: f64,
    aruskas_bersih: f64,
    discount_rate: f64,
    bobot_cost_pct: f64,
}

fn map_payload_to_input(data: &RequestPayload) -> cost_approach::ValuationInput {
    cost_approach::ValuationInput {
        fob_idr: data.fob_idr,
        nama_aset: data.nama_aset.clone(),
        _merek: data.merek.clone(),
        negara_asal: data.negara_asal.clone(),
        harga_akuisisi: data.harga_akuisisi,
        _tanggal_akuisisi: data.tanggal_akuisisi.clone(),
        kurs_historis: data.kurs_historis,
        kurs_saat_ini: data.kurs_saat_ini,
        indeks_historis: data.indeks_historis,
        indeks_saat_ini: data.indeks_saat_ini,
        kirim_lokal_dan_handling: data.kirim_lokal_dan_handling,
        pondasi_dan_instalasi: data.pondasi_dan_instalasi,
        overhead_idc_ei: data.overhead_idc_ei,
        umur_efektif_bulan: data.umur_efektif_bulan,
        total_umur_bulan: data.total_umur_bulan,
        keusangan_fungsional: data.keusangan_fungsional,
        keusangan_ekonomis: data.keusangan_ekonomis,
        aruskas_bersih: data.aruskas_bersih,
        discount_rate: data.discount_rate,
        bobot_cost_pct: data.bobot_cost_pct,
    }
}

async fn handle_evaluation(data: web::Json<RequestPayload>) -> impl Responder {
    let input = map_payload_to_input(&data);
    match cost_approach::hitung_komprehensif(input) {
        Ok(res) => HttpResponse::Ok().json(res),
        Err(err) => HttpResponse::BadRequest().body(err),
    }
}

async fn handle_export_excel(data: web::Json<RequestPayload>) -> impl Responder {
    let input = map_payload_to_input(&data);
    let res = match cost_approach::hitung_komprehensif(input) {
        Ok(r) => r,
        Err(e) => return HttpResponse::BadRequest().body(e),
    };

    match cost_approach::generate_audit_excel(&res, &data.nama_aset, &data.merek) {
        Ok(bytes) => HttpResponse::Ok()
        .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
        .insert_header(("Content-Disposition", "attachment; filename=Master_Kertas_Kerja_Audit_ME.xlsx"))
        .body(bytes),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

async fn index(_req: HttpRequest) -> actix_web::Result<NamedFile> {
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("frontend/index.html");
    Ok(NamedFile::open(path)?)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8080);
    let bind_address = format!("0.0.0.0:{port}");
    println!("🏭 Enterprise M&E Valuation System aktif di http://{bind_address}");

    HttpServer::new(|| {
        let cors = Cors::permissive();
        App::new()
        .wrap(cors)
        .route("/", web::get().to(index))
        .route("/api/evaluate", web::post().to(handle_evaluation))
        .route("/api/export-excel", web::post().to(handle_export_excel))
    })
    .bind(bind_address)?
    .run()
    .await
}
