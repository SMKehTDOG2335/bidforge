"use strict";

const element = (id) => document.getElementById(id);
const chapters = [...document.querySelectorAll("[data-scene]")];
const priceInput = element("price");
const seek = element("seek");
const play = element("play");
const quotes = element("quotes");
const duration = 90;
const currency = new Intl.NumberFormat("en-IN", {
  style: "currency", currency: "INR", maximumFractionDigits: 0,
});
const scenes = [
  { time: 0, closed: false, price: 50, caption: "Two vendors submitted quotes for 100 headsets. The buyer can see the submission count while prices stay sealed." },
  { time: 16, closed: true, price: 50, caption: "The buyer closes the request. At 50% price weight, Harbor leads. It costs more, but delivers four days sooner and offers a longer warranty." },
  { time: 36, closed: true, price: 80, caption: "The buyer raises the price weight to 80%. Summit’s lower price puts it first. The buyer can now see the trade-off before making a decision." },
  { time: 57, closed: true, price: 80, caption: "The buyer awards Summit the purchase at ₹1,00,300, including GST. Summit’s nine-day delivery meets the request’s deadline.", award: "summit", showAudit: false },
  { time: 73, closed: true, price: 80, caption: "The audit entry records the vendor, amount, score, and price weight used for the award. A business can explain the decision, and vendors can compete against stated criteria.", award: "summit" },
];

let closed = false;
let price = 50;
let award;
let position = 0;
let activeScene = -1;
let timer;
let lastTick;

function scenario() {
  return evaluatorScenarios[price - Number(priceInput.min)];
}

function quoteCard(quote, index) {
  const card = document.createElement("article");
  card.className = "quote";
  card.toggleAttribute("data-leading", index === 0);
  const badge = document.createElement("span");
  badge.className = "ranking";
  badge.textContent = award === quote.id ? "Awarded" : `Rank ${index + 1}`;
  const name = document.createElement("h4");
  name.textContent = quote.vendor;
  const metrics = document.createElement("dl");
  for (const [label, value] of [
    ["Total incl. GST", currency.format(quote.totalPaise / 100)],
    ["Delivery", `${quote.deliveryDays} days`],
    ["Payment terms", `${quote.paymentDays} days`],
    ["Warranty", `${quote.warrantyMonths} months`],
    ["Weighted score", `${quote.score.toFixed(1)} / 100`],
  ]) {
    const term = document.createElement("dt");
    term.textContent = label;
    const definition = document.createElement("dd");
    definition.textContent = value;
    metrics.append(term, definition);
  }
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = award === quote.id ? "Awarded" : "Award this quote";
  button.setAttribute("aria-label", `Award quote to ${quote.vendor}`);
  button.disabled = Boolean(award);
  button.addEventListener("click", () => {
    pauseGuide();
    award = quote.id;
    renderWorkspace();
    element("award-title").focus();
  });
  card.append(badge, name, metrics, button);
  return card;
}

function renderWorkspace(showAudit = true) {
  const { weights, quotes: ranked } = scenario();
  element("status").textContent = award ? "Awarded" : closed ? "Closed · 2 quotes revealed" : "Open · 2 quotes";
  element("sealed").hidden = closed;
  element("evaluation").hidden = !closed;
  element("audit").hidden = !award || !showAudit;
  priceInput.disabled = Boolean(award);
  priceInput.value = price;
  priceInput.setAttribute("aria-valuetext", `${price} percent`);
  element("price-value").textContent = `${price}%`;
  element("other-weights").textContent = `Delivery ${weights.delivery}% · Quality ${weights.quality}% · Reliability ${weights.reliability}% · Terms ${weights.terms}%`;
  if (!closed) {
    quotes.replaceChildren();
    return;
  }
  element("rank-summary").textContent = `${ranked[0].vendor} leads at this weight.`;
  quotes.replaceChildren(...ranked.map(quoteCard));
  const winner = ranked.find((quote) => quote.id === award);
  element("award-detail").textContent = winner
    ? `${winner.vendor} · ${currency.format(winner.totalPaise / 100)} incl. GST · Score ${winner.score.toFixed(1)}/100 · Price weight ${price}%`
    : "";
}

function updateGuide(forceScene = false) {
  const seconds = Math.floor(position);
  seek.value = seconds;
  const elapsed = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  seek.setAttribute("aria-valuetext", `${elapsed} of 1 minute 30 seconds`);
  element("time").textContent = `${elapsed} / 1:30`;
  const next = scenes.findIndex((scene) => scene.time > seconds);
  const selected = next === -1 ? scenes.length - 1 : next - 1;
  if (selected === activeScene && !forceScene) return;
  activeScene = selected;
  const scene = scenes[selected];
  chapters.forEach((chapter, index) => {
    if (index === selected) chapter.setAttribute("aria-current", "step");
    else chapter.removeAttribute("aria-current");
  });
  element("caption").textContent = scene.caption;
  closed = scene.closed;
  price = scene.price;
  award = scene.award;
  renderWorkspace(scene.showAudit);
}

function pauseGuide() {
  clearInterval(timer);
  timer = undefined;
  play.textContent = position === duration ? "Replay" : "Play";
}

function startGuide() {
  if (timer) return;
  if (position === duration) position = 0;
  updateGuide(true);
  lastTick = performance.now();
  play.textContent = "Pause";
  timer = setInterval(() => {
    const now = performance.now();
    position = Math.min(duration, position + (now - lastTick) / 1000);
    lastTick = now;
    updateGuide();
    if (position === duration) pauseGuide();
  }, 200);
}

element("start-guide").addEventListener("click", () => {
  pauseGuide();
  position = 0;
  startGuide();
  play.focus();
});
play.addEventListener("click", () => timer ? pauseGuide() : startGuide());
seek.addEventListener("input", () => {
  position = Number(seek.value);
  pauseGuide();
  updateGuide(true);
});
chapters.forEach((chapter) => chapter.addEventListener("click", () => {
  position = scenes[Number(chapter.dataset.scene)].time;
  pauseGuide();
  updateGuide(true);
}));
element("try-demo").addEventListener("click", () => {
  pauseGuide();
  position = 0;
  updateGuide(true);
  element("workspace").focus();
});
element("close-request").addEventListener("click", () => {
  pauseGuide();
  closed = true;
  renderWorkspace();
  element("compare-title").focus();
});
priceInput.addEventListener("input", () => {
  pauseGuide();
  price = Number(priceInput.value);
  renderWorkspace();
});
element("reset").addEventListener("click", () => {
  pauseGuide();
  position = 0;
  updateGuide(true);
  element("close-request").focus();
});
updateGuide();
