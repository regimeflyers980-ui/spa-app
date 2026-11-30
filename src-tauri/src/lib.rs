use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tauri::{Manager, State};
use chrono::{DateTime, Utc};

#[derive(Serialize, Clone, sqlx::FromRow)]
pub struct Service { pub id: i32, pub name: String, pub price: f64 }

#[derive(Serialize, Clone, sqlx::FromRow)]
pub struct Product { pub id: i32, pub name: String, pub description: String, pub price: f64, pub stock: i32 }

#[derive(Serialize, Clone, sqlx::FromRow)]
pub struct AdminBooking {
    pub id: i32, pub customer_name: String, pub service_name: String, pub booking_time: String, pub created_at: String,
}

// --- AUTHENTICATION STRUCTS ---
#[derive(Deserialize)]
pub struct AuthPayload { pub email: String, pub password: String }

#[derive(Serialize, sqlx::FromRow)]
pub struct User {
    pub id: i32, pub email: String, pub password_hash: String, pub role: String,
}

#[derive(Serialize, Deserialize)]
struct Claims { sub: String, role: String, exp: usize }

const JWT_SECRET: &[u8] = b"super-secret-spa-key-change-in-prod";

#[tauri::command]
async fn signup(state: State<'_, PgPool>, email: String, password: String) -> Result<String, String> {
    let hash = bcrypt::hash(password, 12).map_err(|e| e.to_string())?;
    sqlx::query("INSERT INTO users (email, password_hash, role) VALUES ($1, $2, 'customer')")
        .bind(email).bind(hash).execute(&*state).await.map_err(|_| "Email already exists".to_string())?;
    Ok("Signup successful".to_string())
}

#[tauri::command]
async fn login(state: State<'_, PgPool>, email: String, password: String) -> Result<String, String> {
    let user = sqlx::query_as::<_, User>("SELECT id, email, password_hash, role FROM users WHERE email = $1")
        .bind(&email).fetch_one(&*state).await.map_err(|_| "User not found".to_string())?;
    
    let valid = bcrypt::verify(password, &user.password_hash).map_err(|e| e.to_string())?;
    if !valid { return Err("Invalid password".to_string()); }

    let expiration = Utc::now().checked_add_signed(chrono::Duration::hours(24)).unwrap().timestamp() as usize;
    let claims = Claims { sub: user.email, role: user.role.clone(), exp: expiration };
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(), 
        &claims, 
        &jsonwebtoken::EncodingKey::from_secret(JWT_SECRET).unwrap() // <-- Added .unwrap() here
    ).unwrap();    
    Ok(token) // Return the token to the frontend
}

// --- BOOKING & STORE COMMANDS ---
#[tauri::command]
async fn get_services(state: State<'_, PgPool>) -> Result<Vec<Service>, String> {
    let s = sqlx::query_as::<_, Service>("SELECT id, name, price::float8 as price FROM services").fetch_all(&*state).await.map_err(|e| e.to_string())?;
    Ok(s)
}

#[tauri::command]
async fn book_appointment(state: State<'_, PgPool>, customer_name: String, service_id: i32, booking_time: String) -> Result<String, String> {
    let time: DateTime<Utc> = booking_time.parse().map_err(|_| "Invalid date format")?;
    
    // Check for overlapping bookings (within 1 hour window)
    let conflict = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM bookings WHERE booking_time BETWEEN $1 - interval '59 minutes' AND $1 + interval '59 minutes'"
    ).bind(time).fetch_one(&*state).await.map_err(|e| e.to_string())?;

    if conflict > 0 { return Err("This time slot is already booked. Please choose another.".into()); }

    sqlx::query("INSERT INTO bookings (customer_name, service_id, booking_time) VALUES ($1, $2, $3)")
        .bind(customer_name).bind(service_id).bind(time).execute(&*state).await.map_err(|e| e.to_string())?;

    Ok("Booking confirmed!".to_string())
}

#[tauri::command]
async fn get_products(state: State<'_, PgPool>) -> Result<Vec<Product>, String> {
    let p = sqlx::query_as::<_, Product>("SELECT id, name, description, price::float8 as price, stock FROM products").fetch_all(&*state).await.map_err(|e| e.to_string())?;
    Ok(p)
}

#[tauri::command]
async fn buy_product(state: State<'_, PgPool>, product_id: i32) -> Result<String, String> {
    let p = sqlx::query_as::<_, Product>("SELECT id, name, description, price::float8 as price, stock FROM products WHERE id = $1").bind(product_id).fetch_one(&*state).await.map_err(|_| "Not found")?;
    if p.stock <= 0 { return Err("Out of stock".into()); }
    sqlx::query("UPDATE products SET stock = stock - 1 WHERE id = $1").bind(product_id).execute(&*state).await.map_err(|e| e.to_string())?;
    Ok(format!("Purchased {}", p.name))
}

#[tauri::command]
async fn get_all_bookings(state: State<'_, PgPool>) -> Result<Vec<AdminBooking>, String> {
    let b = sqlx::query_as::<_, AdminBooking>(
        "SELECT b.id, b.customer_name, s.name as service_name, b.booking_time::text, b.created_at::text FROM bookings b JOIN services s ON b.service_id = s.id ORDER BY b.booking_time DESC"
    ).fetch_all(&*state).await.map_err(|e| e.to_string())?;
    Ok(b)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            dotenvy::dotenv().ok();
            let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
            let pool = tauri::async_runtime::block_on(async { PgPoolOptions::new().max_connections(5).connect(&db_url).await.expect("DB connect failed") });
            app.manage(pool);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_services, book_appointment, get_products, buy_product, get_all_bookings, login, signup
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}