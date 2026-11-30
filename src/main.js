import { invoke } from '@tauri-apps/api/core';

let userToken = localStorage.getItem('spa_token');

// --- AUTHENTICATION LOGIC ---
const overlay = document.getElementById('auth-overlay');
const authError = document.getElementById('auth-error');

function checkAuth() {
    if (!userToken) {
        overlay.style.display = 'flex';
    } else {
        overlay.style.display = 'none';
        // If token exists, you could decode it to check role here. 
        // For simplicity, we show the admin toggle only if logged in.
        document.getElementById('toggle-admin-btn').style.display = 'block';
    }
}

document.getElementById('login-btn').addEventListener('click', async () => {
    const email = document.getElementById('auth-email').value;
    const password = document.getElementById('auth-password').value;
    try {
        const token = await invoke('login', { email, password });
        userToken = token;
        localStorage.setItem('spa_token', token);
        authError.textContent = "";
        checkAuth();
    } catch (e) {
        authError.textContent = e;
    }
});

document.getElementById('signup-btn').addEventListener('click', async () => {
    const email = document.getElementById('auth-email').value;
    const password = document.getElementById('auth-password').value;
    try {
        await invoke('signup', { email, password });
        alert("Account created! Please login.");
    } catch (e) {
        authError.textContent = e;
    }
});

// --- BOOKING LOGIC ---
async function loadServices() {
    const services = await invoke('get_services');
    const grid = document.getElementById('services-list');
    const select = document.getElementById('service-select');
    services.forEach(s => {
        grid.innerHTML += `<div class="service-card"><h3>${s.name}</h3><div class="price">$${s.price.toFixed(2)}</div></div>`;
        select.innerHTML += `<option value="${s.id}">${s.name} - $${s.price.toFixed(2)}</option>`;
    });
}

document.getElementById('booking-form').addEventListener('submit', async (e) => {
    e.preventDefault();
    const name = document.getElementById('customer-name').value;
    const serviceId = parseInt(document.getElementById('service-select').value, 10);
    const time = document.getElementById('booking-time').value + ":00Z"; // Convert to ISO format
    const statusDiv = document.getElementById('status-message');
    
    try {
        const res = await invoke('book_appointment', { customerName: name, serviceId, bookingTime: time });
        statusDiv.textContent = res;
        statusDiv.className = 'status success';
        document.getElementById('booking-form').reset();
    } catch (err) {
        statusDiv.textContent = err;
        statusDiv.className = 'status error';
    }
});

// --- ADMIN & PRODUCTS ---
async function loadProducts() {
    const products = await invoke('get_products');
    const grid = document.getElementById('products-list');
    products.forEach(p => {
        grid.innerHTML += `
        <div class="service-card product-card">
            <h3>${p.name}</h3>
            <p style="font-size: 0.9rem;">${p.description}</p>
            <div class="price">$${p.price.toFixed(2)}</div>
            <p style="font-size: 0.8rem;">In stock: ${p.stock}</p>
            <button class="buy-btn" data-id="${p.id}" ${p.stock === 0 ? 'disabled' : ''}>${p.stock === 0 ? 'Out of Stock' : 'Buy Now'}</button>
        </div>`;
    });
    
    document.querySelectorAll('.buy-btn').forEach(btn => {
        btn.addEventListener('click', async (e) => {
            const id = parseInt(e.target.dataset.id);
            try {
                const res = await invoke('buy_product', { productId: id });
                alert(res);
                window.location.reload();
            } catch (err) { alert(err); }
        });
    });
}

document.getElementById('toggle-admin-btn').addEventListener('click', async () => {
    const customerView = document.getElementById('customer-view');
    const adminView = document.getElementById('admin-view');
    
    if (adminView.classList.contains('hidden')) {
        customerView.classList.add('hidden');
        adminView.classList.remove('hidden');
        const bookings = await invoke('get_all_bookings');
        const tbody = document.getElementById('admin-bookings-list');
        tbody.innerHTML = bookings.map(b => `<tr style="border-bottom: 1px solid var(--border-soft);"><td style="padding:10px;">#${b.id}</td><td style="padding:10px;">${b.customer_name}</td><td style="padding:10px;">${b.service_name}</td><td style="padding:10px;">${new Date(b.booking_time).toLocaleString()}</td></tr>`).join('');
    } else {
        adminView.classList.add('hidden');
        customerView.classList.remove('hidden');
    }
});

// Initialize
window.addEventListener('DOMContentLoaded', () => {
    checkAuth();
    loadServices();
    loadProducts();
});