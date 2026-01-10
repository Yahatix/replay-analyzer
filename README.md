# Fortnite Replay Analyzer

This is a web-based tool designed to parse and analyze Fortnite replay files (`.replay`). It's built with SvelteKit and utilizes a Rust-based WebAssembly (WASM) module for client-side replay processing. This means your replay files are analyzed directly in your browser, ensuring privacy as no data is uploaded to a server.

## ✨ Features

-   **Client-Side Analysis:** Replay files are parsed and analyzed entirely within the browser.
-   **Detailed Statistics:** Get insights into game events, player performance, and more.
-   **Leaderboards:** Compare stats from different players in the replay.
-   **Visualizations:** (Coming Soon) Visual representations of game data like player paths and damage events.
-   **No Uploads Required:** Your data stays on your machine, ensuring 100% privacy.

## 🛠️ Tech Stack

-   **Frontend:** [SvelteKit](https://kit.svelte.dev/), [TypeScript](https://www.typescriptlang.org/), [Tailwind CSS](https://tailwindcss.com/)
-   **Core Logic:** [Rust](https://www.rust-lang.org/) compiled to [WebAssembly](https://webassembly.org/)
-   **Build Tools:** [Vite](https://vitejs.dev/), [wasm-pack](https://rustwasm.github.io/wasm-pack/), [pnpm](https://pnpm.io/)

## 🚀 Getting Started

To run this project locally, you will need to have Node.js, pnpm, Rust, and `wasm-pack` installed.

### Prerequisites

-   [Node.js](https://nodejs.org/) (v16 or higher)
-   [pnpm](https://pnpm.io/installation)
-   [Rust](https://www.rust-lang.org/tools/install)
-   [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

### Installation & Development

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-username/replay-analyzer.git
    cd replay-analyzer
    ```

2.  **Install dependencies:**
    ```bash
    pnpm install
    ```

3.  **Build the WASM module and start the development server:**
    This command compiles the Rust code in `wasm-replay-reader` into a WebAssembly module and then starts the SvelteKit development server.
    ```bash
    pnpm dev:wasm
    ```

4.  **Open the app:**
    Navigate to `http://localhost:5173` (or the address shown in your terminal) in your browser.

### Building for Production

To create a production version of the app:

```bash
pnpm build
```

This will create an optimized version of the app in the `build` directory.

## Usage

Once the application is running, simply click the "Upload Replay" button and select a `.replay` file from your computer. The application will process the file and display the available analysis.

## 📄 License

This project is licensed under the MIT License. See the [LICENSE](LICENSE_APACHE) file for details.
