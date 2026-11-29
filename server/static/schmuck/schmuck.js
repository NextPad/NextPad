// Merkt sich das Ausschalten für die nächsten Seiten. Ohne Skript gilt der Schalter je Seite.
(function () {
    var k = document.getElementById('np-schmuck-aus');
    if (!k) return;
    try { k.checked = localStorage.getItem('nextpad-schmuck') === 'aus'; } catch (e) {}
    k.addEventListener('change', function () { try { localStorage.setItem('nextpad-schmuck', k.checked ? 'aus' : 'an'); } catch (e) {} });
})();
