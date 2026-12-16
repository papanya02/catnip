import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open as openFileDialog, save as saveFileDialog } from "@tauri-apps/plugin-dialog";
import { Cat, Eye, EyeOff, KeyRound, LockKeyhole, Plus, Save, ShieldCheck, Sparkles, Trash2, UnlockKeyhole } from "lucide-react";

type Screen = "closed" | "open";
type Entry = { name: string; value?: string };

export default function App() {
  const [screen, setScreen] = useState<Screen>("closed");
  const [path, setPath] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [entries, setEntries] = useState<string[]>([]);
  const [name, setName] = useState("");
  const [value, setValue] = useState("");
  const [revealed, setRevealed] = useState<Entry | null>(null);
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [fileInput, setFileInput] = useState("");
  const [fileOutput, setFileOutput] = useState("");
  const [filePassphrase, setFilePassphrase] = useState("");
  const [showFilePassphrase, setShowFilePassphrase] = useState(false);
  const [fileStatus, setFileStatus] = useState("");
  const [newMasterPassword, setNewMasterPassword] = useState("");
  const [confirmNewMasterPassword, setConfirmNewMasterPassword] = useState("");
  const [vaultStatus, setVaultStatus] = useState("");

  useEffect(() => {
    invoke<string>("default_vault_path").then(setPath).catch(() => setPath(""));
  }, []);

  async function run<T>(action: () => Promise<T>): Promise<T | undefined> {
    setBusy(true);
    setError("");
    try { return await action(); }
    catch (e) { setError(String(e)); return undefined; }
    finally { setBusy(false); }
  }

  async function open(create: boolean) {
    if (!path.trim() || new TextEncoder().encode(password).length < 12) {
      setError("Choose a vault path and use a master password of at least 12 bytes.");
      return;
    }
    if (create && password !== confirmPassword) {
      setError("The master passwords do not match.");
      return;
    }
    const ok = await run(() => invoke("open_vault", { path, password, create }));
    if (ok === true) {
      setScreen("open");
      setPassword("");
      setConfirmPassword("");
      await refresh();
    }
  }

  async function refresh() {
    const result = await run(() => invoke<string[]>("list_entries"));
    if (result) setEntries(result);
  }

  async function addEntry(event: React.FormEvent) {
    event.preventDefault();
    if (!name.trim() || !value) return;
    const ok = await run(() => invoke("put_entry", { name: name.trim(), value }));
    if (ok === true) {
      setName("");
      setValue("");
      await refresh();
    }
  }

  async function generateSecret() {
    const generated = await run(() => invoke<string>("generate_secure_password", { length: 24 }));
    if (generated) setValue(generated);
  }

  async function reveal(entryName: string) {
    const result = await run(() => invoke<string>("get_entry", { name: entryName }));
    if (result !== undefined) setRevealed({ name: entryName, value: result });
  }

  async function remove(entryName: string) {
    const ok = await run(() => invoke("delete_entry", { name: entryName }));
    if (ok === true) {
      if (revealed?.name === entryName) setRevealed(null);
      await refresh();
    }
  }

  async function generateTransferPassphrase() {
    const generated = await run(() => invoke<string>("generate_secure_password", { length: 32 }));
    if (generated) setFilePassphrase(generated);
  }


  async function chooseInputFile() {
    const selected = await run(() => openFileDialog({
      multiple: false,
      directory: false,
      title: "Choose a file to encrypt or decrypt"
    }));
    if (typeof selected === "string") {
      setFileInput(selected);
      setFileOutput("");
      setFileStatus("");
    }
  }

  async function chooseOutputFile(encrypt: boolean) {
    if (!fileInput.trim()) {
      setError("Choose a source file first.");
      return;
    }
    const sourceName = fileInput.slice(Math.max(fileInput.lastIndexOf("/"), fileInput.lastIndexOf("\\")) + 1) || "file";
    const defaultName = encrypt ? sourceName + ".catnip" : sourceName.replace(/\.catnip$/i, ".restored");
    const selected = await run(() => saveFileDialog({
      title: encrypt ? "Save encrypted CATNIP file" : "Save decrypted file",
      defaultPath: defaultName,
      filters: encrypt
        ? [{ name: "CATNIP encrypted file", extensions: ["catnip"] }]
        : [{ name: "All files", extensions: ["*"] }]
    }));
    if (typeof selected === "string") setFileOutput(selected);
  }

  async function transferFile(encrypt: boolean) {
    setFileStatus("");
    if (!fileInput.trim() || !fileOutput.trim() || new TextEncoder().encode(filePassphrase).length < 12) {
      setError("Enter input and output paths and a passphrase of at least 12 bytes.");
      return;
    }
    const command = encrypt ? "encrypt_file_for_transfer" : "decrypt_file_from_transfer";
    const ok = await run(() => invoke<boolean>(command, {
      input: fileInput.trim(),
      output: fileOutput.trim(),
      password: filePassphrase
    }));
    setFilePassphrase("");
    if (ok === true) {
      setFileStatus(encrypt
        ? "Encrypted file created. Send the passphrase to the recipient through a different channel."
        : "File authenticated and decrypted successfully.");
    }
  }


  async function rotateMasterPassword() {
    if (new TextEncoder().encode(newMasterPassword).length < 12 || newMasterPassword !== confirmNewMasterPassword) {
      setError("Enter matching new master passwords of at least 12 bytes.");
      return;
    }
    const ok = await run(() => invoke<boolean>("change_master_password", { newPassword: newMasterPassword }));
    setNewMasterPassword("");
    setConfirmNewMasterPassword("");
    if (ok === true) setVaultStatus("Master password changed. Keep the new password safe.");
  }

  async function createVaultBackup() {
    const destination = await run(() => saveFileDialog({
      title: "Save encrypted CATNIP vault backup",
      defaultPath: "catnip-backup.catnip",
      filters: [{ name: "CATNIP vault", extensions: ["catnip"] }]
    }));
    if (typeof destination !== "string") return;
    const ok = await run(() => invoke<boolean>("backup_vault", { destination }));
    if (ok === true) setVaultStatus("Encrypted backup saved. Open that file as a vault on another device.");
  }

  async function lock() {
    const ok = await run(() => invoke("lock_vault"));
    if (ok === true) {
      setEntries([]);
      setRevealed(null);
      setName("");
      setValue("");
      setPassword("");
      setConfirmPassword("");
      setScreen("closed");
    }
  }

  return (
    <main className="shell">
      <header className="topbar">
        <a className="brand" href="#" aria-label="CATNIP home"><span className="brand-mark"><Cat size={19} /></span><span>catnip<span className="brand-dot">.</span></span></a>
        <div className="top-meta"><span className="status-dot" /> LOCAL ONLY <span className="meta-divider">/</span> ZERO-KNOWLEDGE</div>
        {screen === "open" && <button className="lock-button" onClick={lock}><LockKeyhole size={15} /> Lock vault</button>}
      </header>

      {screen === "closed" ? (
        <section className="gate">
          <div className="eyebrow"><span /> YOUR PRIVATE SPACE</div>
          <div className="hero-icon"><Cat size={30} strokeWidth={1.4} /></div>
          <h1>Your secrets.<br /><em>Yours alone.</em></h1>
          <p className="intro">A quiet place for the things that should stay yours. Encrypted on this device, unlocked only by you.</p>
          <div className="gate-card">
            <label htmlFor="vault-path">VAULT FILE</label>
            <input id="vault-path" value={path} onChange={e => setPath(e.target.value)} placeholder="Path to vault.catnip" spellCheck={false} />
            <label htmlFor="master-password">MASTER PASSWORD</label>
            <div className="password-wrap">
              <input id="master-password" type={showPassword ? "text" : "password"} value={password} onChange={e => setPassword(e.target.value)} placeholder="At least 12 bytes" onKeyDown={e => e.key === "Enter" && open(false)} />
              <button className="icon-button" onClick={() => setShowPassword(!showPassword)} type="button" aria-label="Toggle password visibility">{showPassword ? <EyeOff size={17} /> : <Eye size={17} />}</button>
            </div>
            <label htmlFor="confirm-password">REPEAT MASTER PASSWORD (FOR NEW VAULTS)</label>
            <input id="confirm-password" type="password" value={confirmPassword} onChange={e => setConfirmPassword(e.target.value)} placeholder="Repeat when creating a vault" />
            <button className="primary-button" disabled={busy} onClick={() => open(false)}><UnlockKeyhole size={16} /> Unlock vault</button>
            <button className="secondary-button" disabled={busy} onClick={() => open(true)}><Plus size={16} /> Create a new vault</button>
          </div>
          <div className="trust-line"><ShieldCheck size={15} /> Your master password never leaves this device.</div>
        </section>
      ) : (
        <section className="workspace">
          <div className="workspace-heading">
            <div><div className="eyebrow"><span /> ENCRYPTED VAULT</div><h1>Your <em>private</em> things.</h1><p>Only you can read what lives here.</p></div>
            <div className="count"><strong>{entries.length.toString().padStart(2, "0")}</strong><span>ENTRIES</span></div>
          </div>
          <div className="columns">
            <section className="panel">
              <div className="panel-heading"><span>YOUR ENTRIES</span><span>{entries.length} TOTAL</span></div>
              {entries.length === 0 ? <div className="empty"><KeyRound size={23} /><strong>Nothing stored yet</strong><span>Add your first secret using the form.</span></div> :
                <ul className="entry-list">{entries.map(item => <li key={item}><button className="entry-name" onClick={() => reveal(item)}><KeyRound size={16} />{item}</button><div className="entry-actions"><button className="icon-button" onClick={() => reveal(item)} aria-label={"Reveal " + item}><Eye size={16} /></button><button className="icon-button danger" onClick={() => remove(item)} aria-label={"Delete " + item}><Trash2 size={16} /></button></div></li>)}</ul>}
              {revealed && <div className="revealed"><div><span>SECRET · {revealed.name}</span><button className="icon-button" onClick={() => setRevealed(null)} aria-label="Hide secret"><EyeOff size={16} /></button></div><pre>{revealed.value}</pre></div>}
            </section>
            <section className="panel add-panel">
              <div className="panel-heading"><span>ADD A SECRET</span><Plus size={15} /></div>
              <form onSubmit={addEntry}>
                <label htmlFor="entry-name">NAME</label><input id="entry-name" value={name} onChange={e => setName(e.target.value)} placeholder="e.g. GitHub token" />
                <label htmlFor="entry-value">SECRET VALUE</label><textarea id="entry-value" value={value} onChange={e => setValue(e.target.value)} placeholder="Paste or type a secret…" rows={5} />
                <button className="secondary-button" type="button" disabled={busy} onClick={generateSecret}><Sparkles size={15} /> Generate strong password</button>
                <button className="primary-button" disabled={busy || !name.trim() || !value}><Plus size={16} /> Save encrypted</button>
              </form>
            </section>
          </div>
          <section className="panel file-panel">
            <div className="panel-heading"><span>SECURE FILE TRANSFER</span><LockKeyhole size={15} /></div>
            <p className="file-description">Encrypt any file before sending it to another device. The recipient can decrypt it with the same passphrase. CATNIP never uploads your file.</p>
            <label htmlFor="file-input">SOURCE FILE</label>
            <div className="file-path-row">
              <input id="file-input" value={fileInput} readOnly placeholder="Choose a file…" spellCheck={false} />
              <button className="secondary-button path-button" type="button" disabled={busy} onClick={chooseInputFile}>Browse</button>
            </div>
            <label htmlFor="file-output">SAVE RESULT AS</label>
            <div className="file-path-row">
              <input id="file-output" value={fileOutput} readOnly placeholder="Choose destination…" spellCheck={false} />
              <button className="secondary-button path-button" type="button" disabled={busy || !fileInput} onClick={() => chooseOutputFile(true)}>Encrypt to…</button>
              <button className="secondary-button path-button" type="button" disabled={busy || !fileInput} onClick={() => chooseOutputFile(false)}>Decrypt to…</button>
            </div>
            <label htmlFor="file-passphrase">TRANSFER PASSPHRASE</label>
            <div className="password-wrap file-password-wrap">
              <input id="file-passphrase" type={showFilePassphrase ? "text" : "password"} value={filePassphrase} onChange={e => setFilePassphrase(e.target.value)} placeholder="At least 12 bytes — share separately" />
              <button className="icon-button" type="button" onClick={() => setShowFilePassphrase(!showFilePassphrase)} aria-label="Toggle transfer passphrase visibility">{showFilePassphrase ? <EyeOff size={17} /> : <Eye size={17} />}</button>
            </div>
            <button className="secondary-button generate-transfer" type="button" disabled={busy} onClick={generateTransferPassphrase}><Sparkles size={15} /> Generate random passphrase</button>
            <div className="file-actions">
              <button className="primary-button" disabled={busy} onClick={() => transferFile(true)}><LockKeyhole size={15} /> Encrypt file</button>
              <button className="secondary-button" disabled={busy} onClick={() => transferFile(false)}><UnlockKeyhole size={15} /> Decrypt file</button>
            </div>
            {fileStatus && <p className="file-status" role="status">{fileStatus}</p>}
            <p className="file-warning">Use a long, unique passphrase and send it through a different channel than the encrypted file. Existing output files are never overwritten.</p>
          </section>

          <section className="panel vault-tools-panel">
            <div className="panel-heading"><span>VAULT SECURITY</span><ShieldCheck size={15} /></div>
            <p className="file-description">Backups are copies of the encrypted vault file. They never contain a plaintext export.</p>
            <button className="secondary-button" type="button" disabled={busy} onClick={createVaultBackup}><Save size={15} /> Create encrypted backup</button>
            <div className="vault-password-grid">
              <div>
                <label htmlFor="new-master-password">NEW MASTER PASSWORD</label>
                <input id="new-master-password" type="password" value={newMasterPassword} onChange={e => setNewMasterPassword(e.target.value)} placeholder="At least 12 bytes" />
              </div>
              <div>
                <label htmlFor="confirm-new-master-password">CONFIRM NEW PASSWORD</label>
                <input id="confirm-new-master-password" type="password" value={confirmNewMasterPassword} onChange={e => setConfirmNewMasterPassword(e.target.value)} placeholder="Repeat new password" />
              </div>
            </div>
            <button className="primary-button" type="button" disabled={busy || !newMasterPassword || !confirmNewMasterPassword} onClick={rotateMasterPassword}><LockKeyhole size={15} /> Change master password</button>
            {vaultStatus && <p className="file-status" role="status">{vaultStatus}</p>}
            <p className="file-warning">Store backups somewhere safe. Anyone who obtains a backup still needs the master password to open it.</p>
          </section>
        </section>
      )}

      {error && <div className="error-toast" role="alert">{error}<button onClick={() => setError("")}>×</button></div>}
      <footer><span>CATNIP © 2026</span><span>PRIVATE BY DESIGN <span className="footer-heart">♥</span></span></footer>
    </main>
  );
}
