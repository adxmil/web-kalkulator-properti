# ==========================================
# Modul Kalkulator Pendekatan Pendapatan M&E / Aset (DCF) - SPI 103 & SPI 300
# ==========================================

def hitung_dcf_aset(arus_kas_tahunan, tingkat_diskonto):
    """
    Menghitung Indikasi Nilai Wajar menggunakan metode Discounted Cash Flow (DCF).
    
    Parameter:
    - arus_kas_tahunan (list): Daftar proyeksi arus kas bersih per tahun [Tahun 1, Tahun 2, dst.]
    - tingkat_diskonto (float): Tingkat diskonto / tingkat pengembalian (misal: 0.12 untuk 12%)
    
    Return:
    - float: Total Indikasi Nilai Aset (Present Value)
    """
    if tingkat_diskonto <= -1:
        raise ValueError("Tingkat diskonto tidak valid.")
    
    present_value_total = 0.0
    
    print("\n--- RINCIAN DISKONTO ARUS KAS TAHUNAN ---")
    for tahun, cf in enumerate(arus_kas_tahunan, start=1):
        # Rumus Present Value per tahun: CF / (1 + r)^t
        pv = cf / ((1 + tingkat_diskonto) ** tahun)
        present_value_total += pv
        print(f"Tahun ke-{tahun} | Arus Kas: Rp {cf:,.2f} | PV (Faktor: {1 / ((1 + tingkat_diskonto) ** tahun):.4f}): Rp {pv:,.2f}")
        
    return present_value_total

if __name__ == "__main__":
    print("--- SIMULASI PENILAIAN ASET / MESIN (INCOME APPROACH - DCF) ---")
    
    # Contoh Kasus: Proyeksi arus kas bersih lini produksi selama 5 tahun ke depan
    proyeksi_cf = [
        120000000,  # Tahun 1: Rp 120 Juta
        135000000,  # Tahun 2: Rp 135 Juta
        150000000,  # Tahun 3: Rp 150 Juta
        160000000,  # Tahun 4: Rp 160 Juta
        175000000   # Tahun 5: Rp 175 Juta
    ]
    
    discount_rate = 0.12  # Tingkat diskonto 12% per tahun (mencerminkan risiko aset)
    
    indikasi_nilai = hitung_dcf_aset(proyeksi_cf, discount_rate)
    
    print("----------------------------------------")
    print(f"Tingkat Diskonto (Discount Rate) : {discount_rate * 100:.1f}%")
    print(f"Indikasi Nilai Aset (DCF Value)  : Rp {indikasi_nilai:,.2f}")
    print("----------------------------------------")
