// a link to the app made as `<address>/#/...` (an e-mail, a public page, a bookmark) leads to the shell, which sits at /app/
if(location.hash.startsWith('#/'))location.replace(location.pathname.replace(/[^/]*$/,'')+'app/'+location.hash);
(function(){var t=localStorage.getItem('msk_landing_theme');if(t!=='light'&&t!=='dark')t=matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light';document.documentElement.dataset.theme=t})();
