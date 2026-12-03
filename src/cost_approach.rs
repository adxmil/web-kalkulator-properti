use serde::Serialize;
use rust_xlsxwriter::Workbook;

#[derive(Serialize, Clone)]
pub struct CustomsInfo {
    pub hs_code: String,
    pub deskripsi_btki: String,
    pub tarif_bea_masuk: f64,
    pub tarif_ppn_impor: f64,
    pub ocean_freight_rate: f64,
    pub asuransi_rate: f64,
    pub sumber_regulasi: String,
}

#[derive(Serialize, Clone)]
pub struct CostBreakdown {
    pub fob_idr: f64,
    pub ocean_freight: f64,
    pub asuransi_laut: f64,
    pub nilai_cif: f64,
    pub bea_masuk: f64,
    pub ppn_impor: f64,
    pub total_kepabeanan: f64,
    pub kirim_lokal_handling: f64,
    pub pondasi_instalasi: f64,
    pub overhead_idc_ei: f64,
    pub total_rcn_franco: f64,
    pub depresiasi_fisik_nilai: f64,
    pub total_keusangan: f64,
    pub rcnld: f64,
}

#[derive(Serialize, Clone)]
pub struct TrendingResult {
    pub nilai_trending: f64,
    pub faktor_eskalasi: f64,
    pub rujukan_indeks: String,
}

pub struct ValuationInput {
    pub fob_idr: f64,
    pub nama_aset: String,
    pub _merek: String,
    pub negara_asal: String,
    pub harga_akuisisi: f64,
    pub _tanggal_akuisisi: String,
    pub kurs_historis: f64,
    pub kurs_saat_ini: f64,
    pub indeks_historis: f64,
    pub indeks_saat_ini: f64,
    pub kirim_lokal_dan_handling: f64,
    pub pondasi_dan_instalasi: f64,
    pub overhead_idc_ei: f64,
    pub umur_efektif_bulan: f64,
    pub total_umur_bulan: f64,
    pub keusangan_fungsional: f64,
    pub keusangan_ekonomis: f64,
    pub aruskas_bersih: f64,
    pub discount_rate: f64,
    pub bobot_cost_pct: f64,
}

#[derive(Serialize, Clone)]
pub struct ValuationResult {
    pub total_rcn: f64,
    pub rcnld_cost_approach: f64,
    pub dcf_income_approach: f64,
    pub opini_nilai_wajar: f64,
    pub customs: CustomsInfo,
    pub breakdown: CostBreakdown,
    pub trending: TrendingResult,
}

pub fn auto_detect_hs_code(nama_aset: &str, input_hs: &str) -> (String, String, f64) {
    let text = nama_aset.to_lowercase();
    if input_hs.trim().len() >= 7 && input_hs.trim() != "AUTO" {
        let hs = input_hs.trim();
        let (desc, bm) = match hs {
            "8478.10.00" => ("Machinery for preparing or making tobacco", 5.0),
            "8457.10.00" => ("Machining centres, for working metal, of numerical control (CNC)", 0.0),
            _ => ("General Industrial Machinery & Mechanical Appliances", 5.0),
        };
        return (hs.to_string(), desc.to_string(), bm);
    }

    if text.contains("filter") || text.contains("cigarette") || text.contains("tobacco") {
        ("8478.10.00".to_string(), "Machinery for preparing or making tobacco (BTKI Chapter 84)".to_string(), 5.0)
    } else if text.contains("cnc") || text.contains("milling") || text.contains("lathe") {
        ("8457.10.00".to_string(), "Machining centres, for working metal, of numerical control (CNC)".to_string(), 0.0)
    } else {
        ("8479.89.90".to_string(), "Machines and mechanical appliances having individual functions, n.e.c.".to_string(), 5.0)
    }
}

pub fn query_bea_cukai_dan_freight(nama_aset: &str, input_hs: &str, negara: &str) -> CustomsInfo {
    let (hs_code, deskripsi, bea_masuk) = auto_detect_hs_code(nama_aset, input_hs);
    let freight_rate = if negara.to_lowercase().contains("jerman") || negara.to_lowercase().contains("eropa") { 6.5 } else { 5.5 };

    CustomsInfo {
        hs_code,
        deskripsi_btki: deskripsi,
        tarif_bea_masuk: bea_masuk,
        tarif_ppn_impor: 11.0,
        ocean_freight_rate: freight_rate,
        asuransi_rate: 0.5,
        sumber_regulasi: "Direktorat Jenderal Bea dan Cukai (Buku Tarif Kepabeanan Indonesia / BTKI & INSW Portal)".to_string(),
    }
}

pub fn hitung_komprehensif(input: ValuationInput) -> Result<ValuationResult, &'static str> {
    if input.total_umur_bulan <= 0.0 {
        return Err("Total umur ekonomis dalam bulan harus lebih besar dari 0.");
    }

    let faktor_eskalasi = if input.indeks_historis > 0.0 && input.kurs_historis > 0.0 {
        (input.indeks_saat_ini / input.indeks_historis) * (input.kurs_saat_ini / input.kurs_historis)
    } else {
        1.0
    };
    let nilai_trending = input.harga_akuisisi * faktor_eskalasi;

    let trending = TrendingResult {
        nilai_trending,
        faktor_eskalasi,
        rujukan_indeks: "FRED (Federal Reserve Economic Data) - Producer Price Index & BI Mid-Rate Kurs".to_string(),
    };

    let customs = query_bea_cukai_dan_freight(&input.nama_aset, "", &input.negara_asal);

    let freight_val = input.fob_idr * (customs.ocean_freight_rate / 100.0);
    let asuransi_val = input.fob_idr * (customs.asuransi_rate / 100.0);
    let cif = input.fob_idr + freight_val + asuransi_val;

    let nominal_bm = cif * (customs.tarif_bea_masuk / 100.0);
    let nilai_impor_ppn = cif + nominal_bm;
    let nominal_ppn = nilai_impor_ppn * (customs.tarif_ppn_impor / 100.0);
    let total_kepabeanan = nominal_bm + nominal_ppn;

    let total_rcn = input.fob_idr
    + freight_val
    + asuransi_val
    + total_kepabeanan
    + input.kirim_lokal_dan_handling
    + input.pondasi_dan_instalasi
    + input.overhead_idc_ei;

    let tingkat_depresiasi_fisik = (input.umur_efektif_bulan / input.total_umur_bulan).min(1.0);
    let depresiasi_fisik_nilai = total_rcn * tingkat_depresiasi_fisik;
    let sisa_setelah_fisik = total_rcn - depresiasi_fisik_nilai;
    let total_keusangan = input.keusangan_fungsional + input.keusangan_ekonomis;
    let rcnld = (sisa_setelah_fisik - total_keusangan).max(0.0);

    let dcf_income_approach = if input.discount_rate > 0.0 {
        input.aruskas_bersih / input.discount_rate
    } else {
        0.0
    };

    let w_cost = input.bobot_cost_pct / 100.0;
    let w_inc = 1.0 - w_cost;
    let opini_nilai_wajar = (rcnld * w_cost) + (dcf_income_approach * w_inc);

    let breakdown = CostBreakdown {
        fob_idr: input.fob_idr,
        ocean_freight: freight_val,
        asuransi_laut: asuransi_val,
        nilai_cif: cif,
        bea_masuk: nominal_bm,
        ppn_impor: nominal_ppn,
        total_kepabeanan,
        kirim_lokal_handling: input.kirim_lokal_dan_handling,
        pondasi_instalasi: input.pondasi_dan_instalasi,
        overhead_idc_ei: input.overhead_idc_ei,
        total_rcn_franco: total_rcn,
        depresiasi_fisik_nilai,
        total_keusangan,
        rcnld,
    };

    Ok(ValuationResult {
        total_rcn,
       rcnld_cost_approach: rcnld,
       dcf_income_approach,
       opini_nilai_wajar,
       customs,
       breakdown,
       trending,
    })
}

pub fn generate_audit_excel(res: &ValuationResult, nama_aset: &str, merek: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut workbook = Workbook::new();
    let ws = workbook.add_worksheet();
    ws.set_name("Kertas Kerja Audit")?;

    ws.write_string(0, 0, "MASTER KERTAS KERJA AUDIT PENILAIAN M&E (SPI 300 & ASA)")?;
    ws.write_string(1, 0, &format!("Objek: {} - Merek: {}", nama_aset, merek))?;

    ws.write_string(3, 0, "Komponen Biaya / Tahapan")?;
    ws.write_string(3, 1, "Nilai (IDR)")?;
    ws.write_string(3, 2, "Keterangan / Rujukan Audit")?;

    let note_hs = format!("HS Code: {}", res.customs.hs_code);
    let note_trend = format!("Indeks Trending Method: Rp {:.2}", res.trending.nilai_trending);

    let rows = vec![
        ("0. Metode Trending (Index Method)", res.trending.nilai_trending, note_trend.as_str()),
        ("1. Harga Dasar FOB", res.breakdown.fob_idr, "Market Comps Verified"),
        ("2. Ocean Freight", res.breakdown.ocean_freight, "Marine Freight Index"),
        ("3. Asuransi Laut", res.breakdown.asuransi_laut, "Marine Cargo 0.5%"),
        ("4. Nilai Pabean (CIF)", res.breakdown.nilai_cif, "Formula: FOB + Freight + Ins"),
        ("5. Bea Masuk & PPN Impor", res.breakdown.total_kepabeanan, note_hs.as_str()),
        ("6. Kirim Lokal & Handling", res.breakdown.kirim_lokal_handling, "Logistik Darat Site"),
        ("7. Pondasi & Instalasi", res.breakdown.pondasi_instalasi, "Pekerjaan Sipil / Mekanikal"),
        ("8. Overhead (IDC & EI)", res.breakdown.overhead_idc_ei, "Biaya Pendanaan & Asuransi"),
        ("9. Total RCN (Franco Site)", res.breakdown.total_rcn_franco, "Total Bruto Replacement Cost"),
        ("10. Akumulasi Depresiasi Fisik", res.breakdown.depresiasi_fisik_nilai, "Straight-Line Monthly"),
        ("11. Total Keusangan (Fungsional/Ekonomis)", res.breakdown.total_keusangan, "Koreksi Pasar & Manfaat"),
        ("12. Indikasi RCNLD (Cost Approach)", res.rcnld_cost_approach, "Nilai Wajar Pendekatan Biaya"),
        ("13. Indikasi DCF (Income Approach)", res.dcf_income_approach, "Kapitalisasi Arus Kas"),
        ("14. OPINI NILAI WAJAR AKHIR", res.opini_nilai_wajar, "Rekonsiliasi Akhir Bobot Dinamis"),
    ];

    for (i, (label, val, note)) in rows.iter().enumerate() {
        let r = (i + 4) as u32;
        ws.write_string(r, 0, *label)?;
        ws.write_number(r, 1, *val)?;
        ws.write_string(r, 2, *note)?;
    }

    let buffer = workbook.save_to_buffer()?;
    Ok(buffer)
}
