import { invoke } from '@tauri-apps/api/core';

// 1. Fetch services from Rust and display them
async function loadServices() {
  try {
    const services = await invoke('get_services');
    const grid = document.getElementById('services-list');
    const select = document.getElementById('service-select');

    services.forEach(service => {
      // Add to service cards
      const card = document.createElement('div');
      card.className = 'service-card';
      card.innerHTML = `
        <h3>${service.name}</h3>
        <div class="price">$${service.price.toFixed(2)}</div>
      `;
      grid.appendChild(card);

      // Add to booking dropdown
      const option = document.createElement('option');
      option.value = service.id;
      option.textContent = `${service.name} - $${service.price.toFixed(2)}`;
      select.appendChild(option);
    });
  } catch (error) {
    console.error("Failed to load services:", error);
  }
}

// 2. Handle the Booking Form Submit
document.getElementById('booking-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  
  const name = document.getElementById('customer-name').value;
  const serviceId = parseInt(document.getElementById('service-select').value, 10);
  const statusDiv = document.getElementById('status-message');
  const btn = document.getElementById('book-btn');

  // UI Updates
  btn.textContent = "Processing...";
  btn.disabled = true;
  statusDiv.className = 'status hidden';

  try {
    // Call Rust Backend
    const response = await invoke('book_appointment', { 
      customerName: name, 
      serviceId: serviceId 
    });
    
    // Show Success
    statusDiv.textContent = response;
    statusDiv.className = 'status success';
    
    // Clear form
    document.getElementById('booking-form').reset();
  } catch (error) {
    // Show Error
    statusDiv.textContent = error;
    statusDiv.className = 'status error';
  } finally {
    btn.textContent = "Confirm Booking";
    btn.disabled = false;
  }
});

// Initialize on load
window.addEventListener('DOMContentLoaded', loadServices);