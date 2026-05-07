use actix_web::{get, post, App, HttpResponse, HttpServer, Responder, web};
use serde::Deserialize;
use tera::Tera;

// Struktur untuk menampung data input dari formulir
// Sekarang menampung 3 nilai angka
#[derive(Deserialize)]
struct DataInput {
    angka1: i32,
    angka2: i32,
    angka3: i32,
}

// Handler untuk menampilkan halaman input
#[get("/")]
async fn halaman_input(tera: web::Data<Tera>) -> impl Responder {
    // Render template input.html
    let konten = tera.render("input.html", &tera::Context::new())
        .expect("Gagal merender template");
    
    HttpResponse::Ok().content_type("text/html").body(konten)
}

// Handler untuk memproses data yang dikirim
#[post("/proses")]
async fn proses_input(data: web::Form<DataInput>, tera: web::Data<Tera>) -> impl Responder {
    // Proses penjumlahan ketiga angka
    let hasil_penjumlahan = data.angka1 + data.angka2 + data.angka3;

    // Buat konteks untuk mengirim data ke template
    let mut konteks = tera::Context::new();
    konteks.insert("angka1", &data.angka1);
    konteks.insert("angka2", &data.angka2);
    konteks.insert("angka3", &data.angka3);
    konteks.insert("hasil", &hasil_penjumlahan);

    // Render template hasil.html dengan data yang diterima dan hasil proses
    let konten = tera.render("hasil.html", &konteks)
        .expect("Gagal merender template");
    
    HttpResponse::Ok().content_type("text/html").body(konten)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Inisialisasi Tera, memuat semua file template di folder templates
    let tera = Tera::new("templates/**/*").expect("Gagal memuat file template");

    println!("Server berjalan di http://localhost:8080");

    // Jalankan server Actix Web
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(tera.clone())) // Bagikan data Tera ke semua handler
            .service(halaman_input)
            .service(proses_input)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
