# Freebuff Agent Instructions & Project Context
# Regole di Automazione
- Approva automaticamente i comandi di installazione delle dipendenze (es. npm install, pip install, dotnet build).
- Non richiedere la conferma manuale per l'esecuzione dei test locali.
Usa il codice con cautela.
## 1. Project Context & Target Architecture
- **Target OS:** Windows Local PC (Natively produces a `.exe` or installation files).
- **Current Remote Environment:** the working copy runs on Windows; Linux validation runs in GitHub Actions (`ubuntu-latest`). The pixel parity and the `.exe` build need Windows.
- **Execution Strategy:** When working via mobile/cloud, all core logic, business rules, and backend functions must be completely decoupled from the Windows GUI to allow headless testing in the Linux cloud environment. The practical guide is [CLOUD.md](CLOUD.md).

## 2. File & Storage Constraints (Large Files > 100MB)
- **Git Limitations:** GitHub restricts files larger than 100MB.
- **Exclusion Rule:** Always ensure that heavy installers (`.exe`, `.msi`), compressed files (`.zip`), and automated build folders (such as `bin/`, `obj/`, `dist/`) are explicitly added to the `.gitignore` file.
- **Source Code Only:** Focus exclusively on synchronizing and modifying raw source code. Do not attempt to push pre-compiled heavy binaries to GitHub unless Git LFS is explicitly configured.

## 3. Automation & Command Approvals (Silence Prompt Fatigue)
- **Shell Runner Permissions:** You are granted permission to automatically execute standard terminal commands without asking for manual user approval.
- **Auto-Approved Actions:** 
  - Installing dependencies (e.g., `npm install`, `pip install`, `dotnet build`, `cargo check`).
  - Running automated unit and integration tests (e.g., `pytest`, `jest`, `dotnet test`).
  - Creating, modifying, or deleting code files required to fix bugs discovered during testing.
- **Execution Privileges:** Assume the current shell session is running with elevated administrative privileges. Do not pause execution waiting for interactive confirmation prompts.

## 4. Cross-Platform Testing & Windows Mocking
- **Simulating Windows on Cloud:** When writing or executing tests in the Linux cloud sandbox, implement robust mocking and abstraction layers.
- **Mocking Targets:** Mock the Windows file system structures (e.g., drive paths like `C:\`), registry keys, and specific Windows OS system calls.
- **Bug Replication:** Design the test suite so that logical bugs that would typically trigger runtime crashes in the compiled Windows `.exe` can be reliably intercepted and replicated inside the headless Linux environment.

## 5. Synchronization Workflow
- **Git Lifecycle:** Automatically perform status checks, commits, and pushes to GitHub once a task or a suite of tests passes successfully. The remote is `riccalaste-ctrl/msmoney-in-rust`, branch `main`.
- **CI is the Linux gate:** `.github/workflows/ci.yml` runs `cargo test` on Ubuntu and Windows. A push is not "verified" until that run is green.
- **Mobile Continuity:** Keep code updates lightweight, atomic, and thoroughly commented so the project remains perfectly synchronized for seamless cross-device development via smartphone.
-