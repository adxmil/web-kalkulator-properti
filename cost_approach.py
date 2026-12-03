# ==========================================
# Modul Kalkulator Pendekatan Biaya M&E (Basis Bulanan) - SPI 300
# ==========================================

def hitung_rcnld_bulanan(rcn, umur_efektif_bulan, total_umur_ekonomis_bulan, keusangan_fungsional=0, keusangan_ekonomis=0):
    """
    Menghitung Replacement Cost New Less Depreciation (RCNLD)
    dengan memperhitungkan umur efektif dan total umur dalam satuan BULAN.
    """
    if total_umur_ekonomis_bulan <= 0:
        raise ValueError("Total umur ekonomis dalam bulan harus lebih besar dari 0.")
    
    # 1. Depresiasi Fisik Berbasis Bulan (Straight-Line Monthly)
    tingkat_depresiasi_fisik = min(umur_efektif_bulan / total_umur_ekonomis_bulan, 1.0)
    depresiasi_fisik_nilai = rcn * tingkat_depresiasi_fisik
    
    # 2. Sisa Nilai Sebelum Keusangan
    sisa_setelah_fisik = rcn - depresiasi_fisik_nilai
    
    # 3. Total Keusangan Lainnya (Fungsional & Ekonomis)
    total_keusangan = keusangan_fungsional + keusangan_ekonomis
    
    # 4. Kalkulasi Akhir RCNLD
    rcnld = sisa_setelah_fisik - total_keusangan
    
    # Pastikan nilai tidak negatif
    return max(rcnld, 0.0)

if __name__ == "__main__":
    print("--- SIMULASI PENILAIAN M&E (COST APPROACH - BULANAN) ---")
    
    # Contoh Kasus: Mesin CNC yang baru beroperasi selama 30 bulan dari total 120 bulan (10 tahun)
    rcn_input = 600000000          # Rp 600 Juta (RCN saat ini)
    umur_eff_bulan = 30            # Umur efektif dalam bulan (2.5 tahun)
    total_umur_bulan = 120         # Total umur ekonomis dalam bulan (10 tahun)
    k_fungsional = 15000000        # Keusangan fungsional (Rp 15 Juta)
    k_ekonomis = 5000000           # Keusangan ekonomis (Rp 5 Juta)
    
    hasil_valuasi = hitung_rcnld_bulanan(rcn_input, umur_eff_bulan, total_umur_bulan, k_fungsional, k_ekonomis)
    
    print(f"Replacement Cost New (RCN)       : Rp {rcn_input:,.2f}")
    print(f"Umur Efektif / Total Umur (Bulan) : {umur_eff_bulan} / {total_umur_bulan} Bulan")
    print(f"Indikasi Nilai Wajar (RCNLD)     : Rp {hasil_valuasi:,.2f}")
