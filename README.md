# Payroll dApp - Stellar Retail Solutions

## Project Details 📝

**Project Name:**
* Payroll dApp - Stellar Retail Solutions

**Who We Are:**
* **Team:** yagdung
* **Members:**
    * Hoàng Hà Dũng
    * Nguyễn Văn Ngoc Anh
    * Nguyên Thị Dung

**Project Description:**
This project is a **Payroll dApp** built on the **Stellar blockchain** using **Soroban** smart contracts. It aims to simplify payroll administration for small retail businesses. The dApp allows business owners (Admins) to manage employee wallet addresses and salaries (in USDC tokens) directly on the blockchain. Admins can securely add/update salaries and trigger a bulk payment function. The smart contract then **automatically distributes** the correct USDC amount from the contract's fund to each employee's wallet, ensuring transparent, efficient, and automated payroll processing.

**Vision:** ✨
Our vision is to empower small retail businesses by leveraging blockchain technology for **administrative efficiency**. This Payroll dApp will significantly reduce the time and complexity of traditional payroll, minimizing errors and increasing transparency. By automating salary payments with USDC on the secure Stellar network, we aim to provide retailers with a **cost-effective, reliable, and modern financial tool**, allowing them to focus on growth and customer service in an increasingly digital world.

---

## Software Development Plan 🗺️

1.  **Smart Contract Design & Core Logic (Rust/Soroban):**
    * Define `PayrollContract` struct.
    * Implement storage variables: `ADMIN` (Address), `SALARIES` (Map<Address, i128>).
    * Implement `initialize(admin: Address)` function.
    * Implement `set_salary(employee: Address, amount: i128)` function (Admin only).
    * Implement `remove_employee(employee: Address)` function (Admin only).

2.  **Payment Logic & Getters (Rust/Soroban):**
    * Implement `pay_payroll(token: Address)` function (Admin only) using `token.transfer()`.
    * Implement getter functions: `get_salary(employee: Address)` and `get_all_salaries()`.
    * Implement helper function `check_admin()`.
    * Write comprehensive unit tests (`cargo test`).

3.  **Backend Deployment & Token Setup (Stellar CLI):**
    * Build the contract (`stellar contract build`).
    * Deploy `PayrollContract` to Testnet, save `[PAYROLL_ID]`.
    * Call `initialize` with the Admin's address.
    * Create/Deploy a custom USDC Token contract using the standard token WASM, save `[TOKEN_ID]`.
    * Initialize and Mint USDC tokens to the Admin's account.
    * Transfer USDC from Admin to the `PayrollContract` (`[PAYROLL_ID]`).

4.  **Frontend Setup & Bindings (Astro/TypeScript):**
    * Initialize Astro project (`npm create astro@latest retail_frontend`).
    * Install dependencies (`@stellar/freighter-api`, `@stellar/stellar-sdk`).
    * Generate TypeScript bindings for `PayrollContract` (`stellar contract bindings typescript`).
    * Build the generated bindings package (`npm install`, `npm run build` or using `yarn`).

5.  **Frontend UI & Interaction Logic (Astro/TypeScript):**
    * Create UI in `index.astro` (wallet connection, add employee form, payroll button).
    * Implement client-side JavaScript:
        * `connectWallet()` using Freighter API.
        * `handleSetSalary()` to build/sign/submit `set_salary` transaction.
        * `handlePayPayroll()` to build/sign/submit `pay_payroll` transaction.
        * Add logging/feedback.

6.  **Testing & Deployment:**
    * Test Frontend interaction with Testnet contract via Freighter.
    * Debug transactions.
    * (Optional) Deploy frontend (Vercel, Netlify).

---

## GitHub Readme Draft (Installation) 🛠️

```markdown
# Payroll dApp - Stellar Retail Solutions

A decentralized payroll administration system for small retail businesses on Stellar/Soroban.

## Installation & Setup

### Prerequisites

* **Rust & Cargo:** [rust-lang.org](https://www.rust-lang.org/)
* **Stellar CLI (v23+):** [developers.stellar.org/docs/tools/stellar-cli/install](https://developers.stellar.org/docs/tools/stellar-cli/install)
* **Node.js (v20+):** [nodejs.org](https://nodejs.org/)
* **Git:** [git-scm.com/downloads](https://git-scm.com/downloads)
* **Freighter Wallet:** [freighter.app](https://www.freighter.app/)

### Backend (Smart Contract) Setup

1.  **Clone Repository:**
    ```bash
    git clone <your-repo-url>
    cd <your-repo-name>/payroll_contract
    ```

2.  **Build Contract:**
    ```bash
    stellar contract build
    ```
    *(Builds contract in `contracts/payroll`)*

3.  **Run Tests (Optional):**
    ```bash
    cargo test
    ```

4.  **Deploy & Setup on Testnet:**
    *(Follow detailed steps in documentation/tutorial for deploying `PayrollContract`, creating/deploying USDC Token, initializing, minting, and funding.)*
    * **Record:** `[PAYROLL_ID]` and `[TOKEN_ID]`.

### Frontend Setup

1.  **Navigate to Frontend:**
    ```bash
    cd ../retail_frontend
    ```

2.  **Install Dependencies:**
    ```bash
    npm install
    ```

3.  **Generate Bindings:**
    * Replace `[PAYROLL_ID]` with your deployed ID.
    ```bash
    stellar contract bindings typescript --contract-id [PAYROLL_ID] --output-dir packages/payroll_contract
    ```

4.  **Build Bindings Package:**
    ```bash
    cd packages/payroll_contract
    # Try npm first, use npx yarn if needed
    npm install
    npm run build
    # or: npx yarn install && npx yarn run build
    cd ../..
    ```

5.  **Configure Contract IDs:**
    * Open `src/pages/index.astro`.
    * Update `PAYROLL_CONTRACT_ID` and `TOKEN_CONTRACT_ID` constants.

6.  **Run Dev Server:**
    ```bash
    npm run dev
    ```

7.  **Access dApp:** Open `http://localhost:4321` (or the provided address).
