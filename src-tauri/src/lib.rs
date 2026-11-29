use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

// 1. Define the data structures
#[derive(Serialize, Clone)]
pub struct Service {
    pub id: u32,
    pub name: String,
    pub price: f64,
}

#[derive(Deserialize)]
pub struct BookingRequest {
    pub customer_name: String,
    pub service_id: u32,
}

// 2. Create an in-memory database for now (we'll swap this for PostgreSQL later)
pub struct AppState {
    pub services: Mutex<Vec<Service>>,
    pub bookings: Mutex<Vec<String>>,
}

// 3. Define a Tauri Command: Fetch Services
#[tauri::command]
fn get_services(state: State<'_, AppState>) -> Vec<Service> {
    let services = state.services.lock().unwrap();
    services.clone()
}

// 4. Define a Tauri Command: Book an Appointment
#[tauri::command]
fn book_appointment(
    state: State<'_, AppState>,
    customer_name: String,
    service_id: u32,
) -> Result<String, String> {
    // Validation logic
    if customer_name.trim().is_empty() {
        return Err("Customer name cannot be empty.".into());
    }

    let services = state.services.lock().unwrap();
    
    // Find the service
    if let Some(service) = services.iter().find(|s| s.id == service_id) {
        let confirmation = format!(
            "Success! {} is booked for a {} (${:.2}).",
            customer_name, service.name, service.price
        );
        
        // Save to our mock database
        let mut bookings = state.bookings.lock().unwrap();
        bookings.push(confirmation.clone());
        
        Ok(confirmation)
    } else {
        Err("Service not found.".into())
    }
}

// 5. Boot up the app
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize our mock database with some spa services
    let initial_services = vec![
        Service { id: 1, name: "Full Body Massage".into(), price: 60.00 },
        Service { id: 2, name: "Manicure".into(), price: 25.00 },
        Service { id: 3, name: "Pedicure".into(), price: 35.00 },
        Service { id: 4, name: "Facial Treatment".into(), price: 50.00 },
    ];

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            services: Mutex::new(initial_services),
            bookings: Mutex::new(vec![]),
        })
        .invoke_handler(tauri::generate_handler![get_services, book_appointment])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}