# Quick start

## One binary

```powershell
cd frontend
npm install
npm run build
cd ../backend-rs
cargo run --release
```

Open http://localhost:8080.

## Development

```powershell
# terminal 1
cd backend-rs
cargo run

# terminal 2
cd frontend
npm install
npm run dev
```

Open http://localhost:5173.

## Tests

```powershell
cd backend-rs
cargo test

cd ../frontend
npm run typecheck
npm run test:run
```
