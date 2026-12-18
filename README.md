# Sideload Mac

Build a single-page marketing/download website for "Sideload" (a Mac app that installs .ipa apps on iPhones). Recreate the HTML below EXACTLY as the home page (route /) in React + Tailwind: same layout, copy, colors (#0E5A47 deep green accent, #7BC96F dot, white background, #F4F6F5 steps band), fonts (Fraunces serif headings with italic words, DM Sans body, from Google Fonts), the green panel with the white mock app card, and the mobile rules from the @media (max-width:700px) block (hide nav, stack full-width buttons, tighter padding). Keep every Download for Mac link pointing to https://github.com/capemountco-cell/mailboxapp/releases/latest/download/Sideload.dmg . No backend, no login, no database, no extra pages or sections, and do not add an iPhone app download. Set the page title to "Sideload — Download".

<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Sideload — Download</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Fraunces:ital,opsz,wght@0,9..144,500;1,9..144,500&amp;family=DM+Sans:wght@400;500;600&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#FFFFFF}
a{color:#0E5A47}a:hover{color:#0A4334}
.btn:hover{filter:brightness(1.12)}
.nav a:hover{color:#0E5A47}
@media (max-width:700px){
.nav{display:none!important}
.hdr{padding:16px!important}
.logo{font-size:26px!important}
.hdr-btn{min-height:44px!important;padding:0 14px!important;font-size:14px!important}
.hero{padding:32px 20px 40px!important;gap:18px!important}
.badge{font-size:13px!important;text-align:left}
.hero h1 br{display:none}
.lede{font-size:17px!important}
.ctas{flex-direction:column;align-self:stretch}
.ctas a{justify-content:center}
.panel-wrap{padding:0 12px!important}
.panel{padding:20px 12px!important}
.card{padding:16px!important;gap:16px!important}
.card-btns span{flex:1 1 140px;justify-content:center}
.feat{padding:40px 20px!important}
.how-in{padding:56px 20px!important}
.how-in h2{margin-bottom:24px!important}
.step{padding:22px!important}
.final{padding:64px 20px!important}
.foot{flex-direction:column;padding:20px!important}
}
</style>
</head><body>
<div style="background: #FFFFFF; color: #1C2421; font-family: 'DM Sans', system-ui, sans-serif; font-size: 17px; line-height: 1.55">

<header class="hdr" style="max-width: 1200px; margin: 0 auto; padding: 24px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 16px">
<span class="logo" style="font-family: Fraunces, Georgia, serif; font-weight: 500; font-size: 32px; letter-spacing: -0.02em; color: #0E5A47">Sideload<span style="color: #7BC96F">.</span></span>
<nav class="nav" style="display: flex; flex-wrap: wrap; gap: 32px; font-size: 16px">
<a href="#how" style="color: #3A4440; text-decoration: none">How it works</a>
<a href="#features" style="color: #3A4440; text-decoration: none">Features</a>
<a href="#download" style="color: #3A4440; text-decoration: none">Download</a>
</nav>
<a class="btn hdr-btn" href="https://github.com/capemountco-cell/mailboxapp/releases/latest/download/Sideload.dmg" style="display: flex; align-items: center; min-height: 48px; padding: 0 22px; border-radius: 6px; background: #0E5A47; color: #fff; text-decoration: none; font-weight: 600; font-size: 16px">Download for Mac</a>
</header>

<section class="hero" style="max-width: 1200px; margin: 0 auto; padding: 64px 24px 56px; display: flex; flex-direction: column; align-items: center; text-align: center; gap: 24px">
<div class="badge" style="display: flex; align-items: center; border: 1px solid #D9DEDB; border-radius: 4px; font-size: 15px; overflow: hidden">
<span style="background: #CDEFD9; color: #0A4334; font-weight: 600; padding: 4px 10px">New</span>
<span style="padding: 4px 12px; color: #3A4440">Install on every connected iPhone at once</span>
</div>
<h1 style="margin: 0; font-family: Fraunces, Georgia, serif; font-weight: 500; font-size: clamp(44px, 7vw, 88px); line-height: 1.04; letter-spacing: -0.035em; max-width: 900px">Put <em>any</em> app on<br>your iPhone. <em>Yours.</em></h1>
<p class="lede" style="margin: 0; font-size: 20px; color: #4E5955; max-width: 700px">Pick an .ipa file, choose your Apple ID, and Sideload installs it. No jailbreak, no developer tools, nothing to set up.</p>
<div id="download" class="ctas" style="display: flex; flex-wrap: wrap; justify-content: center; gap: 12px; margin-top: 8px">
<a class="btn" href="https://github.com/capemountco-cell/mailboxapp/releases/latest/download/Sideload.dmg" style="display: flex; align-items: center; gap: 10px; min-height: 52px; padding: 0 26px; border-radius: 6px; background: #0E5A47; color: #fff; text-decoration: none; font-weight: 600">Download for Mac</a>
</div>
<p style="margin: 0; font-size: 14px; color: #5E6965">Free. Needs a Mac and a free Apple ID.</p>
</section>

<section class="panel-wrap" style="max-width: 1200px; margin: 0 auto; padding: 0 24px">
<div class="panel" style="border-radius: 6px; padding: clamp(24px, 6vw, 96px) clamp(16px, 4vw, 48px); background: radial-gradient(40% 50% at 85% 15%, #5FBF5A 0%, rgba(95,191,90,0) 70%), radial-gradient(30% 35% at 15% 85%, #4CB04A 0%, rgba(76,176,74,0) 70%), #127451; display: flex; justify-content: center">
<div class="card" style="width: 100%; max-width: 640px; background: #fff; border-radius: 6px; padding: 32px; display: flex; flex-direction: column; gap: 20px; box-shadow: 0 24px 60px rgba(0,0,0,0.18)">
<div style="display: flex; align-items: center; gap: 16px; padding: 16px; border: 1px solid #E3E7E5; border-radius: 6px">
<div style="width: 64px; height: 64px; border-radius: 15px; background: linear-gradient(140deg, #FF8A5B, #E2456E); display: flex; align-items: center; justify-content: center; flex-shrink: 0">
<svg width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 11h16"></path><path d="M6 11c0-3.3 2.7-6 6-6s6 2.7 6 6"></path><path d="M5 11l1.5 8h11L19 11"></path></svg>
</div>
<div style="flex: 1; min-width: 0; text-align: left">
<div style="font-weight: 600; font-size: 18px">Your App</div>
<div style="font-size: 14px; color: #5E6965">YourApp.ipa · ready to install</div>
</div>
<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#0E5A47" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" role="img" aria-label="Loaded"><path d="M5 12l5 5 9-10"></path></svg>
</div>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 12px; text-align: left">
<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-size: 13px; font-weight: 600; color: #5E6965">Apple ID</span>
<div style="display: flex; align-items: center; justify-content: space-between; min-height: 44px; padding: 0 14px; border: 1px solid #D9DEDB; border-radius: 6px; font-size: 15px">you@icloud.com
<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#5E6965" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6"></path></svg>
</div>
</div>
<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-size: 13px; font-weight: 600; color: #5E6965">Install on</span>
<div style="display: flex; align-items: center; justify-content: space-between; min-height: 44px; padding: 0 14px; border: 1px solid #D9DEDB; border-radius: 6px; font-size: 15px">All 2 iPhones
<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#5E6965" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6"></path></svg>
</div>
</div>
</div>
<div class="card-btns" style="display: flex; flex-wrap: wrap; gap: 12px">
<span style="display: flex; align-items: center; gap: 10px; min-height: 48px; padding: 0 22px; border-radius: 6px; background: #111; color: #fff; font-weight: 600">Install
<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14"></path><path d="M13 6l6 6-6 6"></path></svg>
</span>
<span style="display: flex; align-items: center; gap: 10px; min-height: 48px; padding: 0 22px; border-radius: 6px; border: 1px solid #1C2421; font-weight: 600">Choose another</span>
</div>
<div style="display: flex; flex-direction: column; gap: 8px; text-align: left">
<div style="display: flex; justify-content: space-between; font-size: 14px; color: #4E5955"><span>Installing on iPhone (1 of 2)…</span><span>64%</span></div>
<div style="height: 6px; border-radius: 3px; background: #E3E7E5"><div style="width: 64%; height: 6px; border-radius: 3px; background: #0E5A47"></div></div>
</div>
</div>
</div>
</section>

<section id="features" class="feat" style="max-width: 1200px; margin: 0 auto; padding: 48px 24px; display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 24px">
<div style="display: flex; flex-direction: column; gap: 4px"><span style="font-family: Fraunces, Georgia, serif; font-size: 24px">Your own Apple ID</span><span style="font-size: 15px; color: #5E6965">Free or paid. Saved accounts, picked from a list.</span></div>
<div style="display: flex; flex-direction: column; gap: 4px"><span style="font-family: Fraunces, Georgia, serif; font-size: 24px">Every iPhone at once</span><span style="font-size: 15px; color: #5E6965">Install on one connected phone, or all of them.</span></div>
<div style="display: flex; flex-direction: column; gap: 4px"><span style="font-family: Fraunces, Georgia, serif; font-size: 24px">See what you picked</span><span style="font-size: 15px; color: #5E6965">The app's icon shows up as soon as it's loaded.</span></div>
</section>

<section id="how" style="background: #F4F6F5">
<div class="how-in" style="max-width: 1200px; margin: 0 auto; padding: 80px 24px">
<h2 style="margin: 0 0 40px; font-family: Fraunces, Georgia, serif; font-weight: 500; font-size: clamp(34px, 4.5vw, 52px); letter-spacing: -0.03em; line-height: 1.1">Three steps. <em>That's it.</em></h2>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 20px">
<div style="background: #fff; border: 1px solid #E3E7E5; border-radius: 6px; padding: 28px; display: flex; flex-direction: column; gap: 10px">
<span style="font-weight: 600; font-size: 14px; color: #0E5A47">Step 1</span>
<h3 style="margin: 0; font-size: 21px; font-weight: 600">Install Sideload on your Mac</h3>
<p style="margin: 0; color: #4E5955; font-size: 16px">Open the download and drag Sideload to Applications.</p>
</div>
<div style="background: #fff; border: 1px solid #E3E7E5; border-radius: 6px; padding: 28px; display: flex; flex-direction: column; gap: 10px">
<span style="font-weight: 600; font-size: 14px; color: #0E5A47">Step 2</span>
<h3 style="margin: 0; font-size: 21px; font-weight: 600">Plug in your iPhone</h3>
<p style="margin: 0; color: #4E5955; font-size: 16px">Use a cable that carries data. Sideload finds it by itself.</p>
</div>
<div style="background: #fff; border: 1px solid #E3E7E5; border-radius: 6px; padding: 28px; display: flex; flex-direction: column; gap: 10px">
<span style="font-weight: 600; font-size: 14px; color: #0E5A47">Step 3</span>
<h3 style="margin: 0; font-size: 21px; font-weight: 600">Pick an app, click Install</h3>
<p style="margin: 0; color: #4E5955; font-size: 16px">Choose an .ipa, pick your Apple ID and Sideload does the rest.</p>
</div>
</div>
</div>
</section>

<section class="final" style="max-width: 1200px; margin: 0 auto; padding: 96px 24px; display: flex; flex-direction: column; align-items: center; text-align: center; gap: 24px">
<h2 style="margin: 0; font-family: Fraunces, Georgia, serif; font-weight: 500; font-size: clamp(34px, 4.5vw, 56px); letter-spacing: -0.03em; line-height: 1.08">Ready when <em>you</em> are.</h2>
<div class="ctas" style="display: flex; flex-wrap: wrap; justify-content: center; gap: 12px">
<a class="btn" href="https://github.com/capemountco-cell/mailboxapp/releases/latest/download/Sideload.dmg" style="display: flex; align-items: center; min-height: 52px; padding: 0 26px; border-radius: 6px; background: #0E5A47; color: #fff; text-decoration: none; font-weight: 600">Download for Mac</a>
</div>
</section>

<footer class="foot" style="max-width: 1200px; margin: 0 auto; padding: 24px; border-top: 1px solid #E3E7E5; display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; font-size: 14px; color: #5E6965">
<span>Sideload</span>
<span>Apps signed with a free Apple ID need re-installing every 7 days.</span>
</footer>

</div>
</body></html>

This project was built with [Lovable](https://lovable.dev).

**Live app**: https://sideload-mac.lovable.app

## Build with Lovable

Continue developing this project in the [Lovable editor](https://lovable.dev/projects/cb6b826f-2fd6-47c7-ad50-f7979eb9b7d2).

- **Ship faster**: describe what you want to build and Lovable handles the code.
- **Stay in sync**: every change made in Lovable is committed straight to this repository.
- **Full ownership**: this code is yours. Push to `main` on GitHub and your changes sync back into Lovable, ready for your next prompt.

## Development

Prefer working locally? You need Node.js and npm — [install with nvm](https://github.com/nvm-sh/nvm#installing-and-updating).

```sh
git clone <this-repository-url>
cd <repository-name>
npm i
npm run dev
```

## Sideload for Windows

The app itself is in [`sideload/`](sideload): `engine` (signs an .ipa with the user's Apple ID and installs it over the cable) and `windows` (the Windows app: one window, Windows' built-in WebView2). Pushing to `main` builds `Sideload.exe` on a Windows runner and publishes it as the latest release, which the site's [/pc](https://sideload-mac.lovable.app/pc) page links to.

On the PC the iPhone is reached through Apple's own driver, which the free Apple Devices app from the Microsoft Store (or iTunes) installs; Sideload tells the user when it's missing.

Build it yourself on Windows: `cd sideload && cargo build --release -p sideload-windows` (needs Rust with the MSVC toolchain).
