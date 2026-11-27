# Rust + WebAssembly Particle Sandbox

**[Live Demo](https://frandelber.github.io/wasm-particles/)**

<table>
  <tr>
    <td>
      <img src="screenshot.png" alt="Particle Physics Sandbox Screenshot" width="460" />
    </td>
    <td align="center" valign="middle">
      <img src="qr.png" alt="Scan to open Molecule Viewer on mobile" width="140" />
      <br />
      <sub>Scan for mobile demo</sub>
    </td>
  </tr>
</table>


A real-time 10,000-particle physics simulation built with **Rust** and **WebAssembly**, using zero-copy linear memory sharing with an HTML5 `<canvas>`.

## Dependencies & Setup

1. **Install Rust & Cargo** (Linux/macOS/WSL):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
   *(On Windows, download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs) — Visual Studio C++ prerequisites may also be required.)*

2. **Add the WebAssembly target & `wasm-pack`:**
   ```bash
   rustup target add wasm32-unknown-unknown
   cargo install wasm-pack
   ```

3. **Python 3** (used only to serve static files locally; pre-installed on most Linux/macOS systems).

## Build & Run

```bash
git clone git@github.com:frandelber/wasm-particles.git
cd wasm-particles

# Compile Rust to WebAssembly (outputs to ./pkg/)
wasm-pack build --target web

# Start a local static server (restricted to localhost)
python3 -m http.server 8080 --bind 127.0.0.1
```

Open `http://localhost:8080` in your browser and **click or touch and hold** anywhere on the canvas to attract particles.

