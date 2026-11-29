use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tauri::{Manager, State};

#[derive(Serialize, Clone, sqlx::FromRow)]
pub struct Service {
    pub id: i32,
    pub name: String,
    pub price: f64,
}

#[derive(Deserialize)]
pub struct BookingRequest {
    pub customer_name: String,
    pub service_id: i32,
}

#[derive(Serialize, Clone, sqlx::FromRow)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub description:String,
    pub price: f64,
    pub stock: i32,
}

// 1. Fetch Services from Postgres
#[tauri::command]
async fn get_services(state: State<'_, PgPool>) -> Result<Vec<Service>, String> {
    let services = sqlx::query_as::<_, Service>("SELECT id, name, price::float8 as price FROM services")
        .fetch_all(&*state)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(services)
}

// 2. Book Appointment in Postgres
#[tauri::command]
async fn book_appointment(
    state: State<'_, PgPool>,
    customer_name: String,
    service_id: i32,
) -> Result<String, String> {
    if customer_name.trim().is_empty() {
        return Err("Customer name cannot be empty.".into());
    }

    // Fetch the service name for the confirmation message
    let service = sqlx::query_as::<_, Service>("SELECT id, name, price::float8 as price FROM services WHERE id = $1")
        .bind(service_id)
        .fetch_one(&*state)
        .await
        .map_err(|_| "Service not found.".to_string())?;

    // Insert the booking
    sqlx::query("INSERT INTO bookings (customer_name, service_id) VALUES ($1, $2)")
        .bind(&customer_name)
        .bind(service_id)
        .execute(&*state)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!(
        "Success! {} is booked for a {} (${:.2}).",
        customer_name, service.name, service.price
    ))
}

#[tauri::command]
async fn get_products(state: State<'_, PgPool>) -> Result<Vec<Product>, String> {
    let products = sqlx::query_as::<_, Product>("SELECT id, name, description, price::float8 as price, stock FROM products")
        .fetch_all(&*state)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(products)
}

#[tauri::command]
async fn buy_product(state: State<'_, PgPool>, product_id: i32) -> Result<String, String> {
    // 1. Check stock
    let product = sqlx::query_as::<_, Product>("SELECT id, name, description, price::float8 as price, stock FROM products WHERE id = $1")
        .bind(product_id)
        .fetch_one(&*state)
        .await
        .map_err(|_| "Product not found.".to_string())?;

    if product.stock <= 0 {
        return Err(format!("Sorry, {} is out of stock.", product.name));
    }

    // 2. Reduce stock
    sqlx::query("UPDATE products SET stock = stock - 1 WHERE id = $1")
        .bind(product_id)
        .execute(&*state)
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Successfully purchased {} for ${:.2}!", product.name, product.price))
}

#[derive(Serialize, Clone, sqlx::FromRow)]
pub struct AdminBooking {
    pub id: i32,
    pub customer_name: String,
    pub service_name: String,
    pub created_at: String,
}

#[tauri::command]
async fn get_all_bookings(state: State<'_, PgPool>) -> Result<Vec<AdminBooking>, String> {
    let bookings = sqlx::query_as::<_, AdminBooking>(
        "SELECT b.id, b.customer_name, s.name as service_name, b.created_at::text 
         FROM bookings b 
         JOIN services s ON b.service_id = s.id 
         ORDER BY b.created_at DESC"
    )
    .fetch_all(&*state)
    .await
    .map_err(|e| e.to_string())?;
    
    Ok(bookings)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Load the .env file
            dotenvy::dotenv().ok();
            let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

            // Initialize the database connection pool
            let pool = tauri::async_runtime::block_on(async {
                PgPoolOptions::new()
                    .max_connections(5)
                    .connect(&db_url)
                    .await
                    .expect("Failed to connect to Postgres")
            });

            // Manage the pool state
            app.manage(pool);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_services, book_appointment])
        .invoke_handler(tauri::generate_handler![
            get_services,
            book_appointment,
            get_products,
            buy_product,
            get_all_bookings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
