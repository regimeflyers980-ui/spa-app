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

// 3. Fetch Products and Render
async function loadProducts() {
  try {
    const products = await invoke('get_products');
    console.log("Data received from Rust:", products); // Add this line!
    const grid = document.getElementById('products-list');

    products.forEach(product => {
      const card = document.createElement('div');
      card.className = 'service-card product-card'; // Reusing service-card style
      card.innerHTML = `
        <h3>${product.name}</h3>
        <p style="font-size: 0.9rem; color: var(--text-muted); margin-bottom: 10px;">${product.description}</p>
        <div class="price">$${product.price.toFixed(2)}</div>
        <p style="font-size: 0.8rem; margin-top: 5px;">In stock: ${product.stock}</p>
        <button class="buy-btn" data-id="${product.id}" ${product.stock === 0 ? 'disabled' : ''}>
          ${product.stock === 0 ? 'Out of Stock' : 'Buy Now'}
        </button>
      `;
      grid.appendChild(card);
    });

    // Add click listeners to buy buttons
    document.querySelectorAll('.buy-btn').forEach(btn => {
      btn.addEventListener('click', async (e) => {
        const id = parseInt(e.target.dataset.id);
        e.target.textContent = "Processing...";
        e.target.disabled = true;
        
        try {
          const response = await invoke('buy_product', { productId: id });
          alert(response); // Simple alert for now
          window.location.reload(); // Refresh to update stock numbers
        } catch (error) {
          alert(error);
          e.target.textContent = "Buy Now";
          e.target.disabled = false;
        }
      });
    });

  } catch (error) {
    console.error("Failed to load products:", error);
  }
}

// Initialize products on load
window.addEventListener('DOMContentLoaded', () => {
    loadProducts();
});

// 4. Admin Dashboard Logic
const toggleBtn = document.getElementById('toggle-admin-btn');
const customerView = document.getElementById('customer-view');
const adminView = document.getElementById('admin-view');

toggleBtn.addEventListener('click', async () => {
    if (adminView.classList.contains('hidden')) {
        // Switch to Admin View
        customerView.classList.add('hidden');
        adminView.classList.remove('hidden');
        toggleBtn.textContent = "Switch to Customer View";
        toggleBtn.style.backgroundColor = "var(--primary)";
        
        // Fetch bookings
        try {
            const bookings = await invoke('get_all_bookings');
            const tbody = document.getElementById('admin-bookings-list');
            tbody.innerHTML = ''; // Clear old data
            
            if (bookings.length === 0) {
                tbody.innerHTML = '<tr><td colspan="4" style="padding: 10px;">No bookings yet.</td></tr>';
                return;
            }

            bookings.forEach(b => {
                const tr = document.createElement('tr');
                tr.style.borderBottom = "1px solid var(--border-soft)";
                // Format the date nicely
                const date = new Date(b.created_at).toLocaleString();
                tr.innerHTML = `
                    <td style="padding: 10px;">#${b.id}</td>
                    <td style="padding: 10px; font-weight: 600;">${b.customer_name}</td>
                    <td style="padding: 10px;">${b.service_name}</td>
                    <td style="padding: 10px; color: var(--text-muted); font-size: 0.9em;">${date}</td>
                `;
                tbody.appendChild(tr);
            });
        } catch (error) {
            console.error("Failed to load admin bookings:", error);
        }
    } else {
        // Switch back to Customer View
        adminView.classList.add('hidden');
        customerView.classList.remove('hidden');
        toggleBtn.textContent = "Switch to Admin View";
        toggleBtn.style.backgroundColor = "var(--text-muted)";
    }
});
