# KindWords API

KindWords API is a gentle, uplifting service built with [Rust](https://www.rust-lang.org/) and [Axum](https://crates.io/crates/axum).  
It delivers motivational words and sentences designed to encourage, inspire, and remind people of their strength.

Powered by the [Candybase](https://crates.io/crates/candybase) crate, KindWords keeps content structured and easy to extend.

---

## ✨ Features
- 🌱 Serve motivational quotes and sentences via REST endpoints
- ⚡ Fast and reliable with Axum
- 🍬 Candybase integration for smooth content handling
- 🌍 Easy to extend with new categories or custom messages

---

## 🚀 Getting Started

### Prerequisites
- Rust (latest stable recommended)
- Cargo package manager

### Endpoints
- `GET /motivate` - Returns a random motivational sentence

### Installation
```bash
git clone https://github.com/nia-cloud-official/kindwords-api.git
cd kindwords-api

cargo build  #or trunk serve

