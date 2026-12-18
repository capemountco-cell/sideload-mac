import { createFileRoute, Link } from "@tanstack/react-router";

// Built by .github/workflows/windows.yml and published as this repository's newest release.
const windowsDownloadUrl =
  "https://github.com/capemountco-cell/sideload-mac/releases/latest/download/Sideload.exe";
const appleDevicesUrl = "https://apps.microsoft.com/detail/9np83lwlpz9k";
const description =
  "Sideload for Windows: plug your iPhone into your PC, pick an .ipa file, choose your Apple ID, and Sideload installs it.";

export const Route = createFileRoute("/pc")({
  head: () => ({
    meta: [
      { title: "Sideload for Windows — Download" },
      { name: "description", content: description },
      { property: "og:title", content: "Sideload for Windows — Download" },
      { property: "og:description", content: description },
      { property: "og:type", content: "website" },
      { name: "twitter:card", content: "summary_large_image" },
    ],
  }),
  component: PcPage,
});

function PcPage() {
  return (
    <div className="sideload-page">
      <header className="hdr frame flex flex-wrap items-center justify-between gap-4">
        <Link to="/" className="logo" style={{ textDecoration: "none" }}>
          Sideload<span>.</span>
        </Link>
        <a className="btn hdr-btn flex items-center" href={windowsDownloadUrl}>
          Download for Windows
        </a>
      </header>

      <section className="hero frame flex flex-col items-center text-center gap-6">
        <div className="badge flex items-center">
          <span className="new">New</span>
          <span className="badge-copy">Now on Windows 10 and 11</span>
        </div>
        <h1>
          Put <em>any</em> app on <br />
          your iPhone. <em>From your PC.</em>
        </h1>
        <p className="lede">
          Plug your iPhone into your PC, pick an .ipa file, choose your Apple ID, and Sideload
          installs it. No jailbreak, no developer tools.
        </p>
        <div id="download" className="ctas hero-ctas flex flex-wrap justify-center gap-3">
          <a className="btn flex items-center gap-2.5" href={windowsDownloadUrl}>
            Download for Windows
          </a>
        </div>
        <p className="free-note">
          Free. Needs Windows 10 or 11 (64-bit), the free Apple Devices app and a free Apple ID.
        </p>
      </section>

      <section id="how" className="how">
        <div className="how-in frame">
          <h2>
            Four steps. <em>That's it.</em>
          </h2>
          <div className="steps grid gap-5">
            <div className="how-card flex flex-col gap-2.5">
              <span>Step 1</span>
              <h3>Get Apple Devices</h3>
              <p>
                Install Apple's free{" "}
                <a href={appleDevicesUrl} target="_blank" rel="noopener noreferrer">
                  Apple Devices app
                </a>{" "}
                from the Microsoft Store. It lets Windows talk to your iPhone. iTunes works too.
              </p>
            </div>
            <div className="how-card flex flex-col gap-2.5">
              <span>Step 2</span>
              <h3>Open Sideload</h3>
              <p>
                Open Sideload.exe from your downloads. If Windows says it protected your PC, click
                More info, then Run anyway.
              </p>
            </div>
            <div className="how-card flex flex-col gap-2.5">
              <span>Step 3</span>
              <h3>Plug in your iPhone</h3>
              <p>
                Use a cable that carries data, unlock the iPhone and tap Trust. Then choose an .ipa,
                enter your Apple ID and click Install.
              </p>
            </div>
            <div className="how-card flex flex-col gap-2.5">
              <span>Step 4</span>
              <h3>Trust it on the iPhone</h3>
              <p>
                Settings › General › VPN &amp; Device Management: trust your Apple ID. Then turn on
                Developer Mode in Settings › Privacy &amp; Security.
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="final frame flex flex-col items-center text-center gap-6">
        <h2>
          Ready when <em>you</em> are.
        </h2>
        <div className="ctas flex flex-wrap justify-center gap-3">
          <a className="btn flex items-center" href={windowsDownloadUrl}>
            Download for Windows
          </a>
        </div>
        <p className="free-note">
          On a Mac? <Link to="/">Get Sideload for Mac</Link>.
        </p>
      </section>
      <footer className="foot frame flex flex-wrap justify-between gap-3">
        <span>Sideload</span>
        <span>Apps signed with a free Apple ID need re-installing every 7 days.</span>
      </footer>
    </div>
  );
}
