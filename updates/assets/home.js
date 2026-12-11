// Home page: the preview's switches flip on once, like "Optimize the rest" in the app.
// Old links to sections of the one-page site (#heads-up, #patch-notes) go to their new pages.
(function () {
  "use strict";
  var moved = { "#heads-up": "/download/", "#patch-notes": "/patch-notes/" };
  if (moved[location.hash]) { location.replace(moved[location.hash]); return; }
  document.addEventListener("DOMContentLoaded", function () {
    var all = Array.prototype.slice.call(document.querySelectorAll("#rows li"));
    var rows = all.filter(function (li) { return li.offsetParent !== null; });  // phones show 4 rows
    var bar = document.getElementById("bar"), label = document.getElementById("bar-label");
    function show() {
      var on = rows.filter(function (li) { return li.classList.contains("on"); }).length;
      bar.style.width = (on / rows.length * 100) + "%";
      label.textContent = on + " of " + rows.length + " recommended boosts on";
    }
    function flip(li) {
      li.classList.add("on");
      li.querySelector(".row-state").textContent = "Optimized by Floppa Boost";
      show();
    }
    show();
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) { rows.forEach(flip); return; }
    rows.forEach(function (li, i) { setTimeout(function () { flip(li); }, 800 + i * 320); });
  });
})();
