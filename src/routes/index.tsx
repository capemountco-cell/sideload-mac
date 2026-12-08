import { createFileRoute } from "@tanstack/react-router";

const downloadUrl = "https://github.com/capemountco-cell/mailboxapp/releases/latest/download/Sideload.dmg";
const description = "Pick an .ipa file, choose your Apple ID, and Sideload installs it. No jailbreak, no developer tools, nothing to set up.";

export const Route = createFileRoute("/")({
  head: () => ({ meta: [
    { title: "Sideload — Download" },
    { name: "description", content: description },
    { property: "og:title", content: "Sideload — Download" },
    { property: "og:description", content: description },
    { property: "og:type", content: "website" },
    { name: "twitter:card", content: "summary_large_image" },
  ] }),
  component: Index,
});

function Chevron() {
  return <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className="chevron"><path d="M6 9l6 6 6-6" /></svg>;
}

function Index() {
  return (
    <div className="sideload-page">
      <header className="hdr frame flex flex-wrap items-center justify-between gap-4">
        <span className="logo">Sideload<span>.</span></span>
        <nav className="nav flex flex-wrap gap-8">
          <a href="#how">How it works</a><a href="#features">Features</a><a href="#download">Download</a>
        </nav>
        <a className="btn hdr-btn flex items-center" href={downloadUrl}>Download for Mac</a>
      </header>

      <section className="hero frame flex flex-col items-center text-center gap-6">
        <div className="badge flex items-center"><span className="new">New</span><span className="badge-copy">Install on every connected iPhone at once</span></div>
        <h1>Put <em>any</em> app on<br />your iPhone. <em>Yours.</em></h1>
        <p className="lede">{description}</p>
        <div id="download" className="ctas hero-ctas flex flex-wrap justify-center gap-3"><a className="btn flex items-center gap-2.5" href={downloadUrl}>Download for Mac</a></div>
        <p className="free-note">Free. Needs a Mac and a free Apple ID.</p>
      </section>

      <section className="panel-wrap frame">
        <div className="panel flex justify-center">
          <div className="card flex flex-col">
            <div className="app-preview flex items-center gap-4">
              <div className="app-icon flex items-center justify-center shrink-0">
                <svg width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M4 11h16" /><path d="M6 11c0-3.3 2.7-6 6-6s6 2.7 6 6" /><path d="M5 11l1.5 8h11L19 11" /></svg>
              </div>
              <div className="app-info flex-1 min-w-0 text-left"><div className="app-name">Your App</div><div className="app-file">YourApp.ipa · ready to install</div></div>
              <svg className="loaded" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" role="img" aria-label="Loaded"><path d="M5 12l5 5 9-10" /></svg>
            </div>
            <div className="account-grid grid gap-3 text-left">
              <div className="mock-field flex flex-col"><span>Apple ID</span><div className="mock-select flex items-center justify-between">you@icloud.com<Chevron /></div></div>
              <div className="mock-field flex flex-col"><span>Install on</span><div className="mock-select flex items-center justify-between">All 2 iPhones<Chevron /></div></div>
            </div>
            <div className="card-btns flex flex-wrap gap-3">
              <span className="install flex items-center gap-2.5">Install<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M5 12h14" /><path d="M13 6l6 6-6 6" /></svg></span>
              <span className="choose flex items-center gap-2.5">Choose another</span>
            </div>
            <div className="progress flex flex-col gap-2 text-left"><div className="progress-label flex justify-between"><span>Installing on iPhone (1 of 2)…</span><span>64%</span></div><div className="progress-track"><div className="progress-fill" /></div></div>
          </div>
        </div>
      </section>

      <section id="features" className="feat frame grid gap-6">
        <div className="flex flex-col gap-1"><span className="feature-title">Your own Apple ID</span><span className="feature-copy">Free or paid. Saved accounts, picked from a list.</span></div>
        <div className="flex flex-col gap-1"><span className="feature-title">Every iPhone at once</span><span className="feature-copy">Install on one connected phone, or all of them.</span></div>
        <div className="flex flex-col gap-1"><span className="feature-title">See what you picked</span><span className="feature-copy">The app's icon shows up as soon as it's loaded.</span></div>
      </section>

      <section id="how" className="how">
        <div className="how-in frame">
          <h2>Three steps. <em>That's it.</em></h2>
          <div className="steps grid gap-5">
            <div className="how-card flex flex-col gap-2.5"><span>Step 1</span><h3>Install Sideload on your Mac</h3><p>Open the download and drag Sideload to Applications.</p></div>
            <div className="how-card flex flex-col gap-2.5"><span>Step 2</span><h3>Plug in your iPhone</h3><p>Use a cable that carries data. Sideload finds it by itself.</p></div>
            <div className="how-card flex flex-col gap-2.5"><span>Step 3</span><h3>Pick an app, click Install</h3><p>Choose an .ipa, pick your Apple ID and Sideload does the rest.</p></div>
          </div>
        </div>
      </section>

      <section className="final frame flex flex-col items-center text-center gap-6"><h2>Ready when <em>you</em> are.</h2><div className="ctas flex flex-wrap justify-center gap-3"><a className="btn flex items-center" href={downloadUrl}>Download for Mac</a></div></section>
      <footer className="foot frame flex flex-wrap justify-between gap-3"><span>Sideload</span><span>Apps signed with a free Apple ID need re-installing every 7 days.</span></footer>
    </div>
  );
}
