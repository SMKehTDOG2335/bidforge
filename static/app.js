const state = { role: 'buyer', vendorId: null, account: null, vendors: [], rfqs: [], view: 'dashboard', selectedId: null, detail: null, evaluation: null, includeHeld: new Set(), priceFocus: 50, toastTimer: 0, authMode: 'register' };
const appRoot = document.querySelector('#app');
const accountLabel = document.querySelector('#account-label');
const signOutButton = document.querySelector('#sign-out');

const esc = (value) => String(value ?? '').replace(/[&<>"']/g, (char) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[char]));
const inr = (paise) => new Intl.NumberFormat('en-IN', { style: 'currency', currency: 'INR', maximumFractionDigits: 0 }).format((Number(paise) || 0) / 100);
const dateTime = (seconds) => new Intl.DateTimeFormat('en-IN', { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(Number(seconds) * 1000));
const initials = (name) => String(name || '?').split(/\s+/).slice(0, 2).map((part) => part[0]).join('').toUpperCase();
const statusLabel = (status) => ({ OPEN: 'Open', CLOSED: 'Closed', AWARDED: 'Awarded', DRAFT: 'Draft' }[status] || status);

async function api(path, options = {}) {
  const response = await fetch(path, { credentials: 'same-origin', ...options, headers: { ...(options.body ? { 'Content-Type': 'application/json' } : {}), ...options.headers } });
  const data = response.status === 204 ? null : await response.json().catch(() => ({}));
  if (!response.ok) {
    const error = new Error(data?.error || `Request failed (${response.status})`);
    error.status = response.status;
    error.data = data;
    throw error;
  }
  return data;
}

function toast(message, isError = false) {
  const node = document.querySelector('#toast');
  node.textContent = message;
  node.classList.toggle('error', isError);
  node.classList.add('show');
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => node.classList.remove('show'), 3200);
}

function setBusy(busy) {
  appRoot.setAttribute('aria-busy', String(busy));
}

function navTitle(view) {
  return ({ dashboard: 'Overview', requests: 'Requests', vendors: 'Vendors', activity: 'Activity', 'create-rfq': 'Publish request' })[view] || 'Overview';
}

function syncNavigation() {
  if (state.account) document.body.classList.remove('signed-out');
  document.querySelector('#breadcrumb-current').textContent = state.selectedId ? 'Request details' : navTitle(state.view);
  document.querySelectorAll('.nav-item').forEach((button) => button.classList.toggle('active', button.dataset.view === state.view));
  if (state.account) {
    accountLabel.textContent = `${state.account.company_name} · ${state.role === 'buyer' ? 'Buyer' : 'Vendor'}`;
    accountLabel.hidden = false;
    signOutButton.hidden = false;
  } else {
    accountLabel.hidden = true;
    signOutButton.hidden = true;
  }
}

async function refreshBootstrap() {
  const data = await api('/api/bootstrap');
  state.account = data.account;
  state.role = data.account.role;
  state.vendorId = data.account.vendor_id;
  state.vendors = data.vendors;
  state.rfqs = data.rfqs;
  syncNavigation();
}

function renderAuth(message = '') {
  state.account = null;
  document.body.classList.add('signed-out');
  appRoot.innerHTML = `<section class="auth-layout"><div class="auth-intro"><div class="eyebrow">BidForge marketplace</div><h1>Better bids start with a clear brief.</h1><p>Buyers publish a requirement. Vendors submit private offers. Buyers compare after the deadline and record the award.</p><div class="auth-steps"><span>01 <strong>Publish</strong></span><span>02 <strong>Bid privately</strong></span><span>03 <strong>Compare & award</strong></span></div></div><section class="panel auth-panel"><div class="auth-tabs"><button class="auth-tab ${state.authMode === 'register' ? 'active' : ''}" type="button" data-action="auth-mode" data-mode="register">Create account</button><button class="auth-tab ${state.authMode === 'login' ? 'active' : ''}" type="button" data-action="auth-mode" data-mode="login">Sign in</button></div><div class="auth-heading"><div class="eyebrow">${state.authMode === 'register' ? 'Join the marketplace' : 'Welcome back'}</div><h2>${state.authMode === 'register' ? 'Create your workspace' : 'Sign in to BidForge'}</h2><p>${state.authMode === 'register' ? 'Choose the account type you will use. It cannot be switched from inside the app.' : 'Use the email and password you registered with.'}</p></div>${message ? `<div class="form-error" role="alert">${esc(message)}</div>` : ''}<form id="auth-form" data-mode="${state.authMode}">${state.authMode === 'register' ? `<div class="form-field"><label for="auth-role">I am joining as</label><select id="auth-role" name="role"><option value="buyer">Buyer</option><option value="vendor">Vendor / seller</option></select></div><div class="form-field"><label for="auth-name">Your name</label><input id="auth-name" name="display_name" autocomplete="name" minlength="2" maxlength="80" required /></div><div class="form-field"><label for="auth-company">Business or organization</label><input id="auth-company" name="company_name" autocomplete="organization" minlength="2" maxlength="120" required /></div><div class="form-field" id="auth-city-wrap" hidden><label for="auth-city">Business location</label><input id="auth-city" name="city" autocomplete="address-level2" maxlength="80" /></div>` : ''}<div class="form-field"><label for="auth-email">Email</label><input id="auth-email" name="email" type="email" autocomplete="email" maxlength="254" required /></div><div class="form-field"><label for="auth-password">Password</label><input id="auth-password" name="password" type="password" autocomplete="${state.authMode === 'register' ? 'new-password' : 'current-password'}" minlength="${state.authMode === 'register' ? '12' : '1'}" maxlength="128" required />${state.authMode === 'register' ? '<small>Use at least 12 characters. No email is sent; a test address is fine for UAT.</small>' : ''}</div><button class="btn auth-submit" type="submit">${state.authMode === 'register' ? 'Create account' : 'Sign in'}</button></form><p class="auth-note">UAT preview: use fictional procurement data. Free hosting may reset records.</p></section></section>`;
  if (state.authMode === 'register') {
    const role = document.querySelector('#auth-role');
    role.addEventListener('change', () => {
      const isVendor = role.value === 'vendor';
      document.querySelector('#auth-city-wrap').hidden = !isVendor;
      document.querySelector('#auth-city').required = isVendor;
    });
  }
  setBusy(false);
}

function rfqItemRow(index) {
  return `<fieldset class="rfq-item"><legend>Line item ${index + 1}</legend><div class="rfq-item-fields"><label>Product or service<input name="item_product" minlength="2" maxlength="120" required /></label><label>Quantity<input name="item_quantity" type="number" min="1" max="1000000" value="1" required /></label><label>Unit<input name="item_unit" maxlength="20" value="each" required /></label><label>GST %<input name="item_gst" type="number" min="0" max="28" value="18" required /></label><button class="text-button" type="button" data-action="remove-rfq-item" aria-label="Remove line item ${index + 1}">Remove</button></div></fieldset>`;
}

function scoringWeightFields(weights = { price: 50, delivery: 20, quality: 15, reliability: 10, terms: 5 }) {
  return [['price', 'Price'], ['delivery', 'Delivery'], ['quality', 'Supplier quality'], ['reliability', 'Reliability'], ['terms', 'Payment and warranty']]
    .map(([key, label]) => `<label>${label} %<input name="weight_${key}" type="number" min="0" max="100" step="1" value="${weights[key]}" required /></label>`)
    .join('');
}

function renderCreateRfq() {
  state.selectedId = null;
  state.detail = null;
  appRoot.innerHTML = `${pageHeading('Buyer workspace', 'Publish a sourcing request', 'Vendors will be able to see the brief and submit sealed bids until the deadline.', '<button class="btn secondary small" data-action="cancel-create">Cancel</button>')}<section class="panel request-form-panel"><form id="rfq-form"><div class="request-form-grid"><div class="form-field form-span"><label for="rfq-title">Request title</label><input id="rfq-title" name="title" placeholder="e.g. Office laptops for a new team" minlength="4" maxlength="120" required /></div><div class="form-field"><label for="rfq-category">Category</label><input id="rfq-category" name="category" placeholder="e.g. IT hardware" minlength="2" maxlength="60" required /></div><div class="form-field"><label for="rfq-budget">Budget (₹)</label><input id="rfq-budget" name="budget" type="number" min="0.01" step="0.01" required /></div><div class="form-field"><label for="rfq-deadline">Accept bids for</label><select id="rfq-deadline" name="closes_in_hours"><option value="24">24 hours</option><option value="72" selected>3 days</option><option value="168">7 days</option><option value="336">14 days</option><option value="720">30 days</option></select></div><div class="form-field"><label for="rfq-delivery">Delivery within (days)</label><input id="rfq-delivery" name="delivery_days" type="number" min="1" max="365" value="14" required /></div></div><div class="request-items-heading"><div><h2>What do you need?</h2><p>Add each item vendors should price in their offer.</p></div><button class="btn secondary small" type="button" data-action="add-rfq-item">Add line item</button></div><div id="rfq-items">${rfqItemRow(0)}</div><section class="criteria-editor" aria-labelledby="criteria-title"><div><h2 id="criteria-title">How will bids be evaluated?</h2><p>Set criteria before publishing. These weights are visible to vendors and stay fixed for the award.</p></div><div class="criteria-fields">${scoringWeightFields()}</div><p id="weight-total-hint" class="filter-note" role="status" aria-live="polite">Weights must total 100%.</p></section><div class="request-publish-footer"><p>Publishing opens the request to all registered vendors. Bid prices stay sealed until the request closes.</p><button class="btn" type="submit">Publish request</button></div></form></section>`;
}

async function render(view = state.view) {
  state.view = view;
  state.selectedId = null;
  state.detail = null;
  state.evaluation = null;
  syncNavigation();
  setBusy(true);
  appRoot.innerHTML = '<div class="page-loading"><span class="loader"></span><span>Loading workspace…</span></div>';
  try {
    if (view === 'create-rfq') renderCreateRfq();
    else if (view === 'dashboard') await renderDashboard();
    else if (view === 'requests') await renderRequests();
    else if (view === 'vendors') renderVendors();
    else await renderActivity();
  } catch (error) {
    appRoot.innerHTML = `<section class="panel empty-state"><div><div class="empty-icon">!</div><strong>Could not load this view</strong><p>${esc(error.message)}</p><button class="btn secondary" data-action="retry">Try again</button></div></section>`;
  } finally { setBusy(false); }
}

function pageHeading(kicker, title, description, action = '') {
  return `<div class="page-heading"><div><div class="eyebrow">${esc(kicker)}</div><h1>${esc(title)}</h1><p>${esc(description)}</p></div>${action ? `<div class="heading-actions">${action}</div>` : ''}</div>`;
}

function kpi(label, value, foot, symbol) {
  return `<article class="kpi"><div class="kpi-top"><span>${esc(label)}</span><span class="kpi-symbol" aria-hidden="true">${symbol}</span></div><div class="kpi-value">${esc(value)}</div><div class="kpi-foot">${foot}</div></article>`;
}

function statusPill(status) {
  return `<span class="status-pill status-${String(status).toLowerCase()}">${esc(statusLabel(status))}</span>`;
}

function countdown(rfq) {
  if (rfq.status === 'CLOSED' || rfq.status === 'AWARDED' || rfq.status === 'DRAFT') return statusLabel(rfq.status);
  const seconds = Number(rfq.closes_at) - Math.floor(Date.now() / 1000);
  if (seconds <= 0) return 'Closing';
  if (seconds < 3600) return `<span class="countdown urgent">${Math.max(1, Math.floor(seconds / 60))} min left</span>`;
  if (seconds < 86400) return `<span class="countdown">${Math.floor(seconds / 3600)} hr left</span>`;
  return `<span class="countdown">${Math.ceil(seconds / 86400)} days left</span>`;
}

async function detailsForAll() {
  return Promise.all(state.rfqs.map(async (rfq) => {
    try { return await api(`/api/rfqs/${encodeURIComponent(rfq.id)}`); }
    catch { return { rfq, items: [], bids: [], events: [] }; }
  }));
}

function rfqRow(rfq, bidCount = 0) {
  return `<tr data-rfq="${esc(rfq.id)}"><td><span class="rfq-title">${esc(rfq.title)}</span><span class="rfq-code">${esc(rfq.code)}</span></td><td><span class="category-tag">${esc(rfq.category)}</span></td><td>${statusPill(rfq.status)}</td><td>${bidCount}</td><td>${inr(rfq.budget_paise)}</td><td>${countdown(rfq)}</td></tr>`;
}

async function renderDashboard() {
  const allDetails = await Promise.all(state.rfqs.map(async (rfq) => {
    try { return await api(`/api/rfqs/${encodeURIComponent(rfq.id)}`); }
    catch { return { rfq, items: [], bids: [] }; }
  }));
  const details = state.role === 'vendor'
    ? allDetails.filter((detail) => detail.rfq.status === 'OPEN' || detail.bids?.length)
    : allDetails;
  const visibleRfqs = details.map((detail) => detail.rfq);
  const responseCount = details.reduce((sum, detail) => sum + (detail.bids?.length || 0), 0);
  let flags = 0;
  if (state.role === 'buyer') {
    for (const rfq of visibleRfqs.filter((entry) => entry.status === 'CLOSED' || entry.status === 'AWARDED')) {
      try { const data = await api(`/api/rfqs/${encodeURIComponent(rfq.id)}/evaluation`); flags += data.anomalies.length; } catch { /* draft/open requests have no evaluation */ }
    }
  }
  const openCount = state.rfqs.filter((rfq) => rfq.status === 'OPEN').length;
  const liveBudget = state.rfqs.filter((rfq) => rfq.status === 'OPEN').reduce((sum, rfq) => sum + rfq.budget_paise, 0);
  const upcoming = visibleRfqs.filter((rfq) => rfq.status === 'OPEN').sort((a, b) => a.closes_at - b.closes_at).slice(0, 3);
  const tableRows = visibleRfqs.map((rfq) => {
    const detail = details.find((entry) => entry.rfq.id === rfq.id);
    return rfqRow(rfq, detail?.bids?.length || 0);
  }).join('');
  const activity = details.flatMap((detail) => (detail.events || []).map((event) => ({ ...event, title: detail.rfq.title }))).sort((a, b) => b.created_at - a.created_at).slice(0, 5);
  const createAction = state.role === 'buyer' ? '<button class="btn small" data-action="create-rfq">Publish a request</button>' : '';
  appRoot.innerHTML = `${pageHeading(state.role === 'buyer' ? 'Buyer workspace' : 'Vendor portal', state.role === 'buyer' ? `Welcome, ${esc(state.account.display_name)}.` : 'Open opportunities', state.role === 'buyer' ? 'Publish a requirement and compare sealed offers from suppliers.' : 'Review buyer requirements and submit your sealed quote.', createAction)}
    <section class="kpi-grid" aria-label="Procurement summary">
      ${kpi(state.role === 'buyer' ? 'Open requests' : 'Available requests', String(openCount).padStart(2, '0'), '<strong>Live</strong> requests accepting bids', '◷')}
      ${kpi(state.role === 'buyer' ? 'Responses received' : 'Your responses', String(responseCount).padStart(2, '0'), 'Across the requests in this view', '▤')}
      ${kpi('Review flags', String(flags).padStart(2, '0'), state.role === 'buyer' ? 'Computed checks on closed bids' : 'Visible to the buyer after close', '⚑')}
      ${kpi('Open budget', inr(liveBudget), 'Across active requests', '₹')}
    </section>
    <div class="dashboard-grid">
      <section class="panel"><div class="panel-header"><div><h2 class="panel-title">${state.role === 'buyer' ? 'Recent requests' : 'Requests open to you'}</h2><p class="panel-subtitle">Select a request to view items, bids, or evaluation.</p></div><button class="text-button" data-view="requests">All requests ↗</button></div>
        ${visibleRfqs.length ? `<div class="table-wrap"><table class="data-table"><thead><tr><th>Request</th><th>Category</th><th>Status</th><th>Responses</th><th>Budget</th><th>Closes in</th></tr></thead><tbody>${tableRows}</tbody></table></div>` : `<div class="empty-state"><div><div class="empty-icon">▤</div><strong>No requests are open</strong><p>New sourcing opportunities will appear here when a buyer publishes them.</p></div></div>`}
      </section>
      <div class="stack">
        <section class="panel"><div class="panel-header"><div><h2 class="panel-title">Closing soon</h2><p class="panel-subtitle">A quick view of active deadlines.</p></div></div><div class="activity-list">${upcoming.length ? upcoming.map((rfq) => `<div class="activity-row"><div class="activity-icon">◷</div><div class="activity-copy"><strong>${esc(rfq.title)}</strong><small>${countdown(rfq)} · ${esc(rfq.code)}</small></div></div>`).join('') : `<div class="empty-state"><div><strong>No active deadlines</strong><p>There are no open requests right now.</p></div></div>`}</div></section>
        <section class="panel"><div class="panel-header"><div><h2 class="panel-title">Recent activity</h2><p class="panel-subtitle">A record of meaningful changes.</p></div><button class="text-button" data-view="activity">View all</button></div><div class="activity-list">${activity.length ? activity.slice(0, 3).map((event) => `<div class="activity-row"><div class="activity-icon">${event.action === 'AWARDED' ? '✓' : '•'}</div><div class="activity-copy"><strong>${esc(event.action.replaceAll('_', ' '))}</strong><small>${esc(event.title)} · ${dateTime(event.created_at)}</small></div></div>`).join('') : `<div class="empty-state"><div><strong>No activity yet</strong><p>Bid submissions and awards will appear here.</p></div></div>`}</div></section>
      </div>
    </div>`;
}

async function renderRequests() {
  const allDetails = await Promise.all(state.rfqs.map((rfq) => api(`/api/rfqs/${encodeURIComponent(rfq.id)}`).catch(() => ({ rfq, bids: [] }))));
  const details = state.role === 'vendor'
    ? allDetails.filter((detail) => detail.rfq.status === 'OPEN' || detail.bids?.length)
    : allDetails;
  const rfqs = details.map((detail) => detail.rfq);
  const rows = rfqs.map((rfq) => rfqRow(rfq, details.find((detail) => detail.rfq.id === rfq.id)?.bids?.length || 0)).join('');
  const createAction = state.role === 'buyer' ? '<button class="btn small" data-action="create-rfq">Publish a request</button>' : '';
  appRoot.innerHTML = `${pageHeading(state.role === 'buyer' ? 'Your sourcing' : 'Marketplace', state.role === 'buyer' ? 'Requests' : 'Opportunities & my bids', state.role === 'buyer' ? 'Track your requirements from publication through award.' : 'Browse open opportunities and revisit requests you bid on.', createAction)}
    <section class="panel"><div class="panel-header"><div><h2 class="panel-title">${rfqs.length} ${rfqs.length === 1 ? 'request' : 'requests'}</h2><p class="panel-subtitle">All values in this workspace are fictional demo data.</p></div></div>
      ${rfqs.length ? `<div class="table-wrap"><table class="data-table"><thead><tr><th>Request</th><th>Category</th><th>Status</th><th>Responses</th><th>Budget</th><th>Closes in</th></tr></thead><tbody>${rows}</tbody></table></div>` : `<div class="empty-state"><div><div class="empty-icon">▤</div><strong>No requests are open yet</strong><p>Buyer requests will appear here when they publish one.</p></div></div>`}
    </section>`;
}

function renderVendors() {
  const cards = state.vendors.map((vendor) => {
    const bids = state.rfqs.reduce((sum, rfq) => sum + (rfq.status === 'DRAFT' ? 0 : 1), 0);
    const rating = Number(vendor.rating) > 0 ? `${Number(vendor.rating).toFixed(1)} / 5` : 'Unrated';
    const onTime = Number(vendor.on_time_rate) > 0 ? `${Math.round(vendor.on_time_rate * 100)}%` : 'No history';
    const sample = /^v\d+$/.test(vendor.id);
    return `<article class="vendor-card"><div class="score-vendor"><span class="vendor-avatar">${esc(initials(vendor.name))}</span><div><h3>${esc(vendor.name)}</h3><p>${esc(vendor.city)} · ${sample ? 'Fictional supplier' : 'Marketplace supplier'}</p></div></div><div class="vendor-metrics"><div><span>Historical rating</span><strong>${rating}</strong></div><div><span>On-time history</span><strong>${onTime}</strong></div><div><span>Requests in demo</span><strong>${bids}</strong></div><div><span>Profile</span><strong>${sample ? 'Sample data' : 'Registered'}</strong></div></div></article>`;
  }).join('');
  appRoot.innerHTML = `${pageHeading('Supply network', 'Vendors', 'A small fictional supplier set for the BidForge demo.')}
    <section class="vendor-card-grid">${cards}</section>`;
}

async function renderActivity() {
  const details = await detailsForAll();
  const events = details.flatMap((detail) => (detail.events || []).map((event) => ({ ...event, title: detail.rfq.title, code: detail.rfq.code }))).sort((a, b) => b.created_at - a.created_at);
  appRoot.innerHTML = `${pageHeading('Audit trail', 'Activity', 'A timestamped record of bids, deadline changes, and awards.')}
    <section class="panel"><div class="panel-header"><div><h2 class="panel-title">Recent events</h2><p class="panel-subtitle">Fictional demo workspace activity.</p></div></div><div class="activity-list">${events.length ? events.map((event) => `<div class="audit-line"><div class="audit-dot">${event.action === 'AWARDED' ? '✓' : '•'}</div><div class="audit-copy"><strong>${esc(event.action.replaceAll('_', ' '))}</strong><p>${esc(event.title)} <span class="mono">${esc(event.code)}</span></p><small>${esc(event.actor)} · ${dateTime(event.created_at)}</small></div></div>`).join('') : `<div class="empty-state"><div><strong>No events yet</strong><p>Changes will be recorded here.</p></div></div>`}</div></section>`;
}

async function openRfq(id, tab = 'overview') {
  state.view = 'requests';
  state.selectedId = id;
  state.detail = null;
  state.evaluation = null;
  state.detailTab = tab;
  syncNavigation();
  setBusy(true);
  appRoot.innerHTML = '<div class="page-loading"><span class="loader"></span><span>Opening request…</span></div>';
  try {
    state.detail = await api(`/api/rfqs/${encodeURIComponent(id)}`);
    if (tab === 'evaluation' && (state.detail.rfq.status === 'CLOSED' || state.detail.rfq.status === 'AWARDED')) {
      state.evaluation = await api(`/api/rfqs/${encodeURIComponent(id)}/evaluation`);
      state.priceFocus = state.evaluation.weights.price;
    }
    renderDetail();
  } catch (error) {
    appRoot.innerHTML = `<section class="panel empty-state"><div><div class="empty-icon">!</div><strong>Request unavailable</strong><p>${esc(error.message)}</p><button class="btn secondary" data-action="back">Back to requests</button></div></section>`;
  } finally { setBusy(false); }
}

function renderDetail() {
  const { rfq, items, bids, events } = state.detail;
  const canManage = state.detail.can_manage === true;
  const closed = rfq.status === 'CLOSED' || rfq.status === 'AWARDED';
  const activeTab = state.detailTab || 'overview';
  const closeAction = state.role === 'buyer' && canManage && rfq.status === 'OPEN' ? '<button class="btn warn small" data-action="close-rfq">Close bids now</button>' : '';
  const sampleNotice = state.role === 'buyer' && !canManage ? '<div class="notice"><span class="notice-icon" aria-hidden="true">i</span><div><strong>Read-only sample</strong>This fictional request demonstrates BidForge. Publish your own request to manage deadlines and awards.</div></div>' : '';
  const summary = `<section class="rfq-summary"><div class="summary-tile"><span>Request</span><strong>${esc(rfq.code)}</strong></div><div class="summary-tile"><span>Budget</span><strong>${inr(rfq.budget_paise)}</strong></div><div class="summary-tile"><span>Delivery target</span><strong>${rfq.delivery_days} days</strong></div><div class="summary-tile"><span>Deadline</span><strong>${rfq.status === 'OPEN' ? dateTime(rfq.closes_at) : statusLabel(rfq.status)}</strong></div></section>`;
  const tabs = `<div class="tab-row" role="tablist" aria-label="Request sections"><button class="tab-btn ${activeTab === 'overview' ? 'active' : ''}" data-tab="overview">Items</button><button class="tab-btn ${activeTab === 'bids' ? 'active' : ''}" data-tab="bids">Bids (${bids.length})</button><button class="tab-btn ${activeTab === 'evaluation' ? 'active' : ''}" data-tab="evaluation" ${closed && state.role === 'buyer' ? '' : 'disabled'}>Evaluation</button><button class="tab-btn ${activeTab === 'activity' ? 'active' : ''}" data-tab="activity">Activity</button></div>`;
  let content = '';
  if (activeTab === 'overview') content = renderItems(items, rfq);
  else if (activeTab === 'bids') content = renderBidTab(rfq, items, bids);
  else if (activeTab === 'evaluation' && closed && state.role === 'buyer') content = renderEvaluation();
  else content = renderDetailActivity(events);
  appRoot.innerHTML = `${pageHeading('Request detail', rfq.title, `${rfq.code} · ${rfq.category}`, closeAction)}${sampleNotice}${summary}${tabs}${content}`;
}

function renderItems(items, rfq) {
  const rows = items.map((item) => `<tr><td><strong>${esc(item.product)}</strong></td><td>${item.quantity.toLocaleString('en-IN')} ${esc(item.unit)}</td><td class="mono">${esc(item.id)}</td><td>${item.expected_gst}%</td></tr>`).join('');
  const criteria = [['price', 'Price'], ['delivery', 'Delivery'], ['quality', 'Supplier quality'], ['reliability', 'Reliability'], ['terms', 'Payment and warranty']];
  const weights = criteria.map(([key, label]) => `<div class="criteria-pill"><span>${label}</span><strong>${rfq.weights[key]}%</strong></div>`).join('');
  return `<div class="detail-toolbar"><h2>Requested line items</h2><span class="muted">Delivery within ${rfq.delivery_days} days</span></div><section class="panel"><div class="table-wrap"><table class="data-table"><thead><tr><th>Item</th><th>Quantity</th><th>Item ID</th><th>Expected GST</th></tr></thead><tbody>${rows || '<tr><td colspan="4">No items available.</td></tr>'}</tbody></table></div></section><section class="panel criteria-panel"><div class="panel-header"><div><h2 class="panel-title">Published scoring criteria</h2><p class="panel-subtitle">These weights were set before bids opened and determine the award ranking.</p></div></div><div class="criteria-summary">${weights}</div></section>`;
}

function renderBidTab(rfq, items, bids) {
  if (state.role === 'vendor' && rfq.status === 'OPEN' && rfq.closes_at > Math.floor(Date.now() / 1000)) return renderBidForm(rfq, items, bids);
  if (rfq.status !== 'CLOSED' && rfq.status !== 'AWARDED') {
    return `<div class="notice"><span class="notice-icon">🔒</span><div><strong>Prices are sealed</strong>Vendor names and submission times are visible. Quote prices stay hidden from the buyer until the deadline.</div></div><section class="panel">${bids.length ? `<div class="table-wrap"><table class="data-table"><thead><tr><th>Vendor</th><th>Submitted</th><th>Price</th></tr></thead><tbody>${bids.map((bid) => `<tr><td>${esc(bid.vendor_name)}</td><td>${dateTime(bid.submitted_at)}</td><td><span class="locked-row"><span class="lock-icon">⌑</span>Sealed</span></td></tr>`).join('')}</tbody></table></div>` : `<div class="empty-state"><div><div class="empty-icon">⌑</div><strong>No responses yet</strong><p>Vendor quotes remain sealed until the request closes.</p></div></div>`}</section>`;
  }
  const rows = bids.map((bid) => `<tr><td><div class="score-vendor"><span class="vendor-avatar">${esc(initials(bid.vendor.name))}</span><div><strong>${esc(bid.vendor.name)}</strong><small>${esc(bid.vendor.city)}</small></div></div></td><td>${dateTime(bid.submitted_at)}</td><td>${bid.lines?.length || 0} line items</td><td>${bid.delivery_days} days</td><td><strong>${inr(bid.lines?.reduce((sum, line) => { const item = items.find((entry) => entry.id === line.item_id); const subtotal = (item?.quantity || 0) * line.unit_price_paise; return sum + subtotal + Math.round(subtotal * line.gst_percent / 100); }, 0) || 0)}</strong></td></tr>`).join('');
  return `<div class="detail-toolbar"><h2>Submitted bids</h2><span class="muted">Prices unlocked after close</span></div><section class="panel"><div class="table-wrap"><table class="data-table"><thead><tr><th>Vendor</th><th>Submitted</th><th>Items</th><th>Delivery</th><th>Gross quote</th></tr></thead><tbody>${rows || '<tr><td colspan="5">No bids were submitted.</td></tr>'}</tbody></table></div></section>`;
}

function renderBidForm(rfq, items, bids) {
  const currentBid = bids[0];
  const currentLines = new Map((currentBid?.lines || []).map((line) => [line.item_id, line]));
  const rows = items.map((item) => {
    const line = currentLines.get(item.id);
    const rupees = line ? (line.unit_price_paise / 100).toFixed(2) : '';
    return `<div class="line-input"><div><strong>${esc(item.product)}</strong><small>${item.quantity.toLocaleString('en-IN')} ${esc(item.unit)} · expected GST ${item.expected_gst}%</small></div><label>Unit price (₹)<input aria-label="Unit price for ${esc(item.product)} in rupees" name="price-${esc(item.id)}" data-price="${esc(item.id)}" type="number" min="0.01" step="0.01" value="${rupees}" required /></label><label>GST %<input aria-label="GST percent for ${esc(item.product)}" name="gst-${esc(item.id)}" data-gst="${esc(item.id)}" type="number" min="0" max="28" step="1" value="${line?.gst_percent ?? item.expected_gst}" required /></label></div>`;
  }).join('');
  return `<div class="detail-toolbar"><h2>${currentBid ? 'Update your quote' : 'Submit a sealed quote'}</h2><span class="locked-row"><span class="lock-icon">⌑</span>Buyer cannot view prices until close</span></div><section class="panel bid-form"><form id="bid-form" data-rfq="${esc(rfq.id)}"><div class="form-grid">${rows}<div class="form-field"><label for="delivery-days">Delivery estimate (days)</label><input id="delivery-days" name="delivery_days" type="number" min="1" max="365" value="${currentBid?.delivery_days || 8}" required /></div><div class="form-field"><label for="payment-days">Payment terms (days)</label><input id="payment-days" name="payment_days" type="number" min="0" max="365" value="${currentBid?.payment_days || 30}" required /></div><div class="form-field"><label for="warranty-months">Warranty (months)</label><input id="warranty-months" name="warranty_months" type="number" min="0" max="120" value="${currentBid?.warranty_months || 12}" required /></div></div><div class="bid-total"><span>Estimated total including GST</span><strong id="bid-total">—</strong></div><div class="heading-actions bid-submit"><button class="btn" type="submit">${currentBid ? 'Save changes' : 'Submit sealed bid'}</button></div></form></section>`;
}

function renderDetailActivity(events) {
  return `<div class="detail-toolbar"><h2>Request activity</h2><span class="muted">Audit trail</span></div><section class="panel"><div class="activity-list">${events.length ? events.map((event) => `<div class="audit-line"><div class="audit-dot">${event.action === 'AWARDED' ? '✓' : '•'}</div><div class="audit-copy"><strong>${esc(event.action.replaceAll('_', ' '))}</strong><p>${esc(event.actor)}</p>${event.detail?.decision_note ? `<p class="award-feedback"><strong>Buyer feedback:</strong> ${esc(event.detail.decision_note)}</p>` : ''}<small>${dateTime(event.created_at)}</small></div></div>`).join('') : '<div class="empty-state"><div><strong>No activity recorded</strong></div></div>'}</div></section>`;
}

function renderEvaluation() {
  const evaluation = state.evaluation;
  if (!evaluation) return '<div class="panel empty-state"><div><span class="loader"></span><p>Evaluating bids…</p></div></div>';
  const publishedWeights = state.detail?.rfq.weights;
  const usesPublishedWeights = publishedWeights && ['price', 'delivery', 'quality', 'reliability', 'terms'].every((key) => Number(evaluation.weights[key]) === Number(publishedWeights[key]));
  const canAward = state.detail?.can_manage && state.detail.rfq.status === 'CLOSED' && usesPublishedWeights && state.includeHeld.size === 0;
  const winner = evaluation.ranking.find((row) => row.status === 'Ranked' && row.score !== null);
  const scoreKeys = [['price', 'Price'], ['delivery', 'Delivery'], ['quality', 'Quality'], ['reliability', 'Reliability'], ['terms', 'Terms']];
  const rankedRows = evaluation.ranking.map((row) => {
    const isRanked = row.status === 'Ranked' || (row.status === 'Held' && state.includeHeld.has(row.bid.id));
    const rankIndex = evaluation.ranking.filter((entry) => entry.status === 'Ranked' || (entry.status === 'Held' && state.includeHeld.has(entry.bid.id))).findIndex((entry) => entry.bid.id === row.bid.id);
    const total = row.total_paise === null ? '—' : inr(row.total_paise);
    const scores = row.scores || {};
    const breakdown = scoreKeys.map(([key, label]) => `<div class="score-cell"><div class="bar-label"><span>${label}</span><span>${scores[key] == null ? '—' : `${Number(scores[key]).toFixed(0)}%`}</span></div><div class="bar-track" role="img" aria-label="${label} score ${scores[key] == null ? 0 : Math.round(scores[key])} out of 100"><div class="bar-fill ${key}" style="width:${Math.max(0, Math.min(100, scores[key] || 0))}%"></div></div></div>`).join('');
    const includedHeld = state.includeHeld.has(row.bid.id);
    const action = includedHeld ? `<button class="text-button" data-action="include-held" data-bid="${esc(row.bid.id)}">Remove from ranking</button>` : row.status === 'Held' && state.detail?.can_manage ? `<button class="text-button" data-action="include-held" data-bid="${esc(row.bid.id)}">Include anyway</button>` : row.status === 'Ranked' && state.role === 'buyer' && canAward ? `<button class="text-button" data-action="award" data-bid="${esc(row.bid.id)}">Award</button>` : '';
    const status = row.status === 'Ranked' ? '' : `<span class="status-pill status-${row.status === 'Held' ? 'held' : 'disqualified'}">${esc(row.status)}</span>`;
    return `<tr><td><span class="rank ${rankIndex === 0 && isRanked ? 'first' : ''}">${rankIndex >= 0 && isRanked ? rankIndex + 1 : '—'}</span></td><td><div class="score-vendor"><span class="vendor-avatar">${esc(initials(row.bid.vendor.name))}</span><div><strong>${esc(row.bid.vendor.name)}</strong><small>${row.bid.delivery_days} day delivery</small></div></div></td><td><strong>${total}</strong></td><td><span class="score-number">${row.score == null ? '—' : Number(row.score).toFixed(1)}</span></td><td>${status}${row.reason ? `<div class="filter-note">${esc(row.reason)}</div>` : ''}</td><td>${action}</td><td>${breakdown}</td></tr>`;
  }).join('');
  const criticalFlags = evaluation.anomalies.filter((flag) => flag.severity === 'CRITICAL').length;
  const winnerCard = winner ? `<section class="winner-card"><div class="winner-kicker">Top ranked supplier</div><div class="winner-name">${esc(winner.bid.vendor.name)}</div><div class="winner-score">${Number(winner.score).toFixed(1)} points · ${inr(winner.total_paise)}</div><p class="winner-explanation">${esc(evaluation.explanation)}</p><div class="winner-actions">${canAward ? `<button class="btn small" data-action="award" data-bid="${esc(winner.bid.id)}">Award supplier</button>` : ''}<button class="btn secondary small" data-action="print">Print summary</button></div></section>` : `<section class="winner-card"><div class="winner-kicker">Evaluation</div><div class="winner-name">No eligible bid yet</div><p class="winner-explanation">${esc(evaluation.explanation)}</p></section>`;
  const anomalies = evaluation.anomalies.length ? evaluation.anomalies.map((flag) => `<article class="anomaly"><div class="anomaly-top"><span class="anomaly-code">${esc(flag.code)}</span><span class="severity severity-${esc(flag.severity)}">${esc(flag.severity)}</span></div><p>${esc(flag.message)}</p><small>${esc(flag.vendor)}</small></article>`).join('') : '<div class="empty-state"><div><div class="empty-icon">✓</div><strong>No quote checks flagged</strong><p>All evaluated quotes passed the current checks.</p></div></div>';
  const weightingNotice = state.includeHeld.size ? 'Held bids are included for review only. Remove them from the ranking before awarding.' : usesPublishedWeights ? 'What-if weights affect only this view. The published criteria determine the award.' : 'This is a what-if ranking. Restore the published criteria before awarding.';
  const restoreAction = usesPublishedWeights && state.includeHeld.size === 0 ? '' : '<button class="btn secondary small" data-action="restore-published-weights">Restore award ranking</button>';
  return `<div class="eval-layout"><div class="stack">${winnerCard}<section class="panel"><div class="panel-header"><div><h2 class="panel-title">Bid ranking</h2><p class="panel-subtitle">Scores are out of 100. Select a bar to read its individual score.</p></div><span class="category-tag">${evaluation.ranking.filter((row) => row.status === 'Ranked').length} eligible</span></div><div class="table-wrap"><table class="data-table score-table"><thead><tr><th>#</th><th>Vendor</th><th>Total</th><th>Score</th><th>Status</th><th>Action</th><th>Score breakdown</th></tr></thead><tbody>${rankedRows || '<tr><td colspan="7">No bids were submitted.</td></tr>'}</tbody></table></div></section></div><aside class="stack"><section class="panel weight-panel"><div class="weight-header"><div><h3>Try another priority</h3><p>Move the price focus to see a what-if ranking.</p></div><span class="kpi-symbol">↗</span></div><div class="weight-focus"><div class="weight-label"><label for="price-focus">Price weight</label><output id="price-output">${state.priceFocus}%</output></div><input id="price-focus" type="range" min="0" max="100" step="5" value="${state.priceFocus}" aria-describedby="price-hint"/><div class="weight-scale"><span>Balanced</span><span>Price first</span></div><span id="price-hint" class="screen-reader">The other scoring weights adjust proportionally.</span></div><p class="filter-note">${criticalFlags ? `${criticalFlags} critical check${criticalFlags === 1 ? '' : 's'} require attention before award. ` : ''}${weightingNotice}</p>${restoreAction}</section><section class="panel"><div class="panel-header"><div><h2 class="panel-title">Quote checks</h2><p class="panel-subtitle">Flags explain what deserves a second look.</p></div><span class="category-tag">${evaluation.anomalies.length} flagged</span></div><div class="anomaly-list">${anomalies}</div></section></aside></div>`;
}

function proportionalWeights(price) {
  const base = state.evaluation?.weights || { delivery: 20, quality: 15, reliability: 10, terms: 5 };
  const keys = ['delivery', 'quality', 'reliability', 'terms'];
  const available = keys.reduce((sum, key) => sum + Number(base[key] || 0), 0);
  const rest = 100 - price;
  let assigned = 0;
  const weights = { price };
  keys.forEach((key, index) => {
    const share = index === keys.length - 1 ? rest - assigned : Math.round(rest * (available ? Number(base[key] || 0) / available : 0.25));
    weights[key] = Math.max(0, share);
    assigned += weights[key];
  });
  return weights;
}

let evalTimer = 0;
async function recalculate(price) {
  if (!state.selectedId) return;
  state.priceFocus = price;
  const output = document.querySelector('#price-output');
  if (output) output.value = `${price}%`;
  try {
    const data = await api(`/api/rfqs/${encodeURIComponent(state.selectedId)}/evaluation`, { method: 'POST', body: JSON.stringify({ weights: proportionalWeights(price), include_held: [...state.includeHeld] }) });
    state.evaluation = data;
    renderDetail();
  } catch (error) { toast(error.message, true); }
}

async function refreshEvaluation() {
  const data = await api(`/api/rfqs/${encodeURIComponent(state.selectedId)}/evaluation`, { method: 'POST', body: JSON.stringify({ weights: proportionalWeights(state.priceFocus), include_held: [...state.includeHeld] }) });
  state.evaluation = data;
  renderDetail();
}

async function restorePublishedWeights() {
  try {
    state.evaluation = await api(`/api/rfqs/${encodeURIComponent(state.selectedId)}/evaluation`);
    state.priceFocus = state.evaluation.weights.price;
    state.includeHeld.clear();
    renderDetail();
  } catch (error) { toast(error.message, true); }
}

async function submitAuth(form) {
  const values = Object.fromEntries(new FormData(form));
  try {
    const result = await api(form.dataset.mode === 'register' ? '/api/auth/register' : '/api/auth/login', {
      method: 'POST', body: JSON.stringify(values),
    });
    state.account = result.account;
    await refreshBootstrap();
    await render('dashboard');
  } catch (error) { renderAuth(error.message); }
}

async function submitRfq(form) {
  const itemRows = [...form.querySelectorAll('.rfq-item')];
  const items = itemRows.map((row) => ({
    product: row.elements.item_product.value.trim(),
    quantity: Number(row.elements.item_quantity.value),
    unit: row.elements.item_unit.value.trim(),
    expected_gst: Number(row.elements.item_gst.value),
  }));
  const values = new FormData(form);
  const weights = { price: Number(values.get('weight_price')), delivery: Number(values.get('weight_delivery')), quality: Number(values.get('weight_quality')), reliability: Number(values.get('weight_reliability')), terms: Number(values.get('weight_terms')) };
  if (Object.values(weights).reduce((sum, weight) => sum + weight, 0) !== 100) {
    toast('Scoring weights must add up to 100%.', true);
    return;
  }
  const body = {
    title: values.get('title').trim(),
    category: values.get('category').trim(),
    budget_paise: Math.round(Number(values.get('budget')) * 100),
    closes_in_hours: Number(values.get('closes_in_hours')),
    delivery_days: Number(values.get('delivery_days')),
    weights,
    items,
  };
  try {
    const result = await api('/api/rfqs', { method: 'POST', body: JSON.stringify(body) });
    await refreshBootstrap();
    toast('Your request is live. Vendors can now submit sealed bids.');
    await openRfq(result.rfq.id);
  } catch (error) { toast(error.message, true); }
}

async function signOut() {
  try { await api('/api/auth/logout', { method: 'POST', body: '{}' }); }
  catch (error) { toast(error.message, true); return; }
  state.account = null;
  state.vendorId = null;
  state.authMode = 'login';
  syncNavigation();
  renderAuth('You have signed out.');
}

async function submitBid(form) {
  const itemInputs = [...form.querySelectorAll('[data-price]')];
  const lines = itemInputs.map((input) => {
    const itemId = input.dataset.price;
    const gstInput = form.querySelector(`[data-gst="${CSS.escape(itemId)}"]`);
    const rupees = Number(input.value);
    return { item_id: itemId, unit_price_paise: Math.round(rupees * 100), gst_percent: Number(gstInput.value) };
  });
  const body = {
    delivery_days: Number(form.elements.delivery_days.value),
    payment_days: Number(form.elements.payment_days.value),
    warranty_months: Number(form.elements.warranty_months.value),
    lines,
  };
  try {
    const result = await api(`/api/rfqs/${encodeURIComponent(form.dataset.rfq)}/bids`, { method: 'POST', body: JSON.stringify(body) });
    toast(result.message);
    await refreshBootstrap();
    await openRfq(form.dataset.rfq, 'bids');
  } catch (error) { toast(error.message, true); }
}

async function closeRfq() {
  if (!state.selectedId || !window.confirm('Close this request now? Vendors will not be able to change their bids.')) return;
  try {
    await api(`/api/rfqs/${encodeURIComponent(state.selectedId)}/close`, { method: 'POST', body: '{}' });
    await refreshBootstrap();
    await openRfq(state.selectedId, 'evaluation');
    toast('Bids are closed. Evaluation is ready.');
  } catch (error) { toast(error.message, true); }
}

async function awardBid(bidId) {
  const row = state.evaluation?.ranking.find((entry) => entry.bid.id === bidId);
  if (!row) return;
  const critical = state.evaluation.anomalies.some((flag) => flag.bid_id === bidId && flag.severity === 'CRITICAL');
  if (!window.confirm(`Award this request to ${row.bid.vendor.name}?`)) return;
  let confirmVendor = null;
  if (critical) {
    confirmVendor = window.prompt(`This bid has a critical quote check. Type the vendor name exactly to confirm: ${row.bid.vendor.name}`);
    if (confirmVendor === null) return;
  }
  const decisionNote = window.prompt('Share a brief award rationale with participating vendors (10–500 characters):');
  if (decisionNote === null) return;
  if (decisionNote.trim().length < 10 || decisionNote.trim().length > 500) {
    toast('Award rationale must be 10 to 500 characters.', true);
    return;
  }
  try {
    await api(`/api/rfqs/${encodeURIComponent(state.selectedId)}/award`, { method: 'POST', body: JSON.stringify({ bid_id: bidId, confirm_vendor: confirmVendor, decision_note: decisionNote.trim() }) });
    await refreshBootstrap();
    await openRfq(state.selectedId, 'evaluation');
    toast(`Award recorded for ${row.bid.vendor.name}.`);
  } catch (error) { toast(error.message, true); }
}

function updateBidTotal() {
  const form = document.querySelector('#bid-form');
  if (!form || !state.detail) return;
  let total = 0;
  state.detail.items.forEach((item) => {
    const price = Number(form.querySelector(`[data-price="${CSS.escape(item.id)}"]`)?.value || 0) * 100;
    const gst = Number(form.querySelector(`[data-gst="${CSS.escape(item.id)}"]`)?.value || 0);
    const taxable = item.quantity * price;
    total += taxable + Math.round(taxable * gst / 100);
  });
  const node = document.querySelector('#bid-total');
  if (node) node.textContent = inr(total);
}

document.addEventListener('click', async (event) => {
  const target = event.target.closest('[data-view],[data-rfq],[data-tab],[data-action]');
  if (!target) return;
  if (target.dataset.view) { await render(target.dataset.view); return; }
  if (target.dataset.rfq) { await openRfq(target.dataset.rfq); return; }
  if (target.dataset.tab) {
    const tab = target.dataset.tab;
    if (tab === 'evaluation' && !state.evaluation) {
      try { state.evaluation = await api(`/api/rfqs/${encodeURIComponent(state.selectedId)}/evaluation`); state.priceFocus = state.evaluation.weights.price; }
      catch (error) { toast(error.message, true); return; }
    }
    state.detailTab = tab;
    renderDetail();
    return;
  }
  const action = target.dataset.action;
  if (action === 'retry') { await render(state.view); }
  else if (action === 'back') { await render('requests'); }
  else if (action === 'cancel-create') { await render('dashboard'); }
  else if (action === 'create-rfq') { await render('create-rfq'); }
  else if (action === 'auth-mode') { state.authMode = target.dataset.mode; renderAuth(); }
  else if (action === 'add-rfq-item') {
    const rows = document.querySelectorAll('.rfq-item');
    if (rows.length >= 30) { toast('A request can include up to 30 line items.', true); return; }
    document.querySelector('#rfq-items').insertAdjacentHTML('beforeend', rfqItemRow(rows.length));
  }
  else if (action === 'remove-rfq-item') {
    const rows = document.querySelectorAll('.rfq-item');
    if (rows.length <= 1) { toast('Keep at least one line item.', true); return; }
    target.closest('.rfq-item').remove();
    document.querySelectorAll('.rfq-item').forEach((row, index) => {
      row.querySelector('legend').textContent = `Line item ${index + 1}`;
      row.querySelector('[data-action="remove-rfq-item"]').setAttribute('aria-label', `Remove line item ${index + 1}`);
    });
  }
  else if (action === 'logout') { await signOut(); }
  else if (action === 'close-rfq') { await closeRfq(); }
  else if (action === 'award') { await awardBid(target.dataset.bid); }
  else if (action === 'restore-published-weights') { await restorePublishedWeights(); }
  else if (action === 'print') { window.print(); }
  else if (action === 'include-held') {
    if (state.includeHeld.has(target.dataset.bid)) state.includeHeld.delete(target.dataset.bid); else state.includeHeld.add(target.dataset.bid);
    await refreshEvaluation();
  }
});

document.addEventListener('submit', (event) => {
  if (event.target.id === 'bid-form') { event.preventDefault(); submitBid(event.target); }
  else if (event.target.id === 'auth-form') { event.preventDefault(); submitAuth(event.target); }
  else if (event.target.id === 'rfq-form') { event.preventDefault(); submitRfq(event.target); }
});

document.addEventListener('input', (event) => {
  if (event.target.form?.id === 'rfq-form' && event.target.name.startsWith('weight_')) {
    const inputs = [...event.target.form.querySelectorAll('[name^="weight_"]')];
    const total = inputs.reduce((sum, input) => sum + Number(input.value || 0), 0);
    const hint = document.querySelector('#weight-total-hint');
    if (hint) hint.textContent = `Total: ${total}%${total === 100 ? ' — ready to publish' : ' — adjust to 100%'}`;
  } else if (event.target.id === 'price-focus') {
    const price = Number(event.target.value);
    state.priceFocus = price;
    const output = document.querySelector('#price-output');
    if (output) output.value = `${price}%`;
    clearTimeout(evalTimer);
    evalTimer = setTimeout(() => recalculate(price), 140);
  } else if (event.target.matches('[data-price],[data-gst]')) updateBidTotal();
});

async function start() {
  try {
    const result = await api('/api/auth/me');
    state.account = result.account;
    await refreshBootstrap();
    await render('dashboard');
  } catch (error) {
    if (error.status === 401) { renderAuth(); return; }
    appRoot.innerHTML = `<section class="panel empty-state"><div><div class="empty-icon">!</div><strong>BidForge could not start</strong><p>${esc(error.message)}</p><p>Try refreshing this page.</p></div></section>`;
    setBusy(false);
  }
}

start();
