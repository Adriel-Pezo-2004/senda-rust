pub fn ejecutar() {
    let alquiler: u64 = 90_050;
    let mantenimiento: u64 = 12_000;
    let total = alquiler + mantenimiento;
    println!("S/ {}.{:02}", total / 100, total % 100);
}
