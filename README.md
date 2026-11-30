# Tauri + Vanilla TS

This template should help get you started developing with Tauri in vanilla HTML, CSS and Typescript.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

# Serenity Spa & Beauty App

A cross-platform, secure, full-stack spa management and e-commerce application built with **Rust**, **Tauri**, **PostgreSQL**, and **Vite**.

## 🚀 Features Implemented
*   **Module 1: Core UI & Backend:** Tauri + Rust backend connected to PostgreSQL via SQLx.
*   **Module 2: Booking System:** Real-time appointment booking with date/time slot selection and double-booking prevention.
*   **Module 3: E-Commerce Store:** Browse beauty products and purchase them with real-time inventory stock deduction.
*   **Module 4: Admin Dashboard:** Secure view to see all upcoming customer bookings.
*   **Module 5: Authentication:** JWT-based login/signup to protect the Admin dashboard.

## 🛠️ Tech Stack
*   **Frontend:** Vanilla HTML, CSS, JavaScript (Vite)
*   **Backend:** Rust (Axum / Tauri core)
*   **Database:** PostgreSQL (SQLx)
*   **Auth:** bcrypt (password hashing) + jsonwebtoken (JWT)

## 💻 How to Run Locally (Development)
1. Ensure PostgreSQL is running and the `.env` file has the correct `DATABASE_URL`.
2. Run the database migrations (see `schema.sql`).
3. Start the frontend and backend:
   ```bash
   cargo tauri dev