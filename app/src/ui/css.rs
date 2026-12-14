//! Embedded Glassmorphism stylesheet matching the Laravel SITUBA "Hijau Puskesmas"
//! design system so a plain `cargo build` ships a complete styled desktop & mobile app.

pub const CSS: &str = r#"
:root {
  --glass-primary: #10B981;
  --glass-primary-dark: #059669;
  --glass-secondary: #34D399;
  --glass-cta: #F59E0B;
  --glass-cta-hover: #EA580C;
  --glass-bg: #F0FDF4;
  --glass-text: #064E3B;
  --glass-heading: #1F2937;
  --glass-text-muted: #334155;
  --muted: #6B7280;
  --muted-light: #9CA3AF;

  --success: #10B981;
  --success-soft: #DCFCE7;
  --success-ink: #166534;
  --danger: #EF4444;
  --danger-soft: #FEE2E2;
  --danger-ink: #991B1B;
  --warning: #F59E0B;
  --warning-soft: #FEF3C7;
  --warning-ink: #92400E;
  --info: #0EA5E9;
  --info-soft: #DBEAFE;
  --info-ink: #1E40AF;

  --line: rgba(229, 231, 235, 0.85);
  --glass-border: 1px solid rgba(255, 255, 255, 0.65);
  --glass-shadow: 0 8px 32px 0 rgba(16, 185, 129, 0.14);
  --card-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.05), 0 2px 4px -1px rgba(0, 0, 0, 0.03);
  --radius-lg: 1rem;
  --radius-md: 0.75rem;
}

* { box-sizing: border-box; }

html {
  margin: 0;
  padding: 0;
  min-height: 100%;
  overflow-x: clip;
  overscroll-behavior-y: none;
}

body {
  margin: 0;
  padding: 0;
  min-height: 100%;
  overflow-x: clip;
  -webkit-tap-highlight-color: transparent;
  background-color: var(--glass-bg);
  background-image:
    radial-gradient(circle at 15% 50%, rgba(37, 99, 235, 0.08) 0%, transparent 28%),
    radial-gradient(circle at 85% 30%, rgba(249, 115, 22, 0.08) 0%, transparent 28%),
    radial-gradient(circle at 50% 0%, rgba(16, 185, 129, 0.08) 0%, transparent 40%);
  background-attachment: fixed;
  color: var(--glass-text);
  font-family: "Inter", "Segoe UI Variable", "Segoe UI", -apple-system, BlinkMacSystemFont, Roboto, sans-serif;
  font-size: 14px;
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}

#main { min-height: 100vh; }

button, input, select, textarea { font: inherit; color: inherit; }
button { cursor: pointer; }
a { color: var(--glass-primary-dark); text-decoration: none; }

button:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible, a:focus-visible, .table-scroll:focus-visible {
  outline: 2px solid var(--glass-primary);
  outline-offset: 2px;
}

/* Custom scrollbar */
::-webkit-scrollbar { width: 8px; height: 8px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb { background: #cbd5e1; border-radius: 4px; }
::-webkit-scrollbar-thumb:hover { background: #94a3b8; }

/* ---------------------------------------------------------- Glass surfaces */
.glass-panel {
  background: rgba(255, 255, 255, 0.68);
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
  border: var(--glass-border);
  box-shadow: var(--glass-shadow);
  border-radius: var(--radius-lg);
}

.glass-card {
  background: rgba(255, 255, 255, 0.78);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: var(--glass-border);
  box-shadow: var(--card-shadow);
  border-radius: var(--radius-lg);
  padding: 24px;
  position: relative;
}

.glass-card + .glass-card { margin-top: 20px; }

.hover-lift {
  transition: transform 0.2s cubic-bezier(0.4, 0, 0.2, 1), box-shadow 0.2s ease, border-color 0.2s ease;
}
.hover-lift:hover {
  transform: translateY(-4px);
  border-color: rgba(255, 255, 255, 0.95);
  box-shadow: 0 20px 25px -5px rgba(15, 23, 42, 0.08), 0 10px 10px -5px rgba(15, 23, 42, 0.04);
}

.card-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 20px;
  padding-bottom: 16px;
  border-bottom: 1px solid rgba(229, 231, 235, 0.6);
}
.card-title { font-size: 18px; font-weight: 700; color: var(--glass-heading); margin: 0; letter-spacing: -0.02em; }
.card-sub { color: var(--muted); font-size: 13px; margin: 3px 0 0; }

/* --------------------------------------------------------------- Buttons */
.btn, .glass-button, .glass-button-cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border-radius: 12px;
  padding: 10px 18px;
  font-weight: 700;
  font-size: 13px;
  border: 1px solid transparent;
  transition: all 0.2s ease;
  white-space: nowrap;
}

.btn {
  background: rgba(255, 255, 255, 0.85);
  border-color: rgba(203, 213, 225, 0.9);
  color: #374151;
}
.btn:hover { background: #ffffff; border-color: #94a3b8; }

.btn-primary, .glass-button {
  background: var(--glass-primary);
  color: #ffffff;
  box-shadow: 0 4px 14px 0 rgba(16, 185, 129, 0.32);
}
.btn-primary:hover, .glass-button:hover {
  background: var(--glass-primary-dark);
  transform: translateY(-1px);
  box-shadow: 0 6px 20px rgba(16, 185, 129, 0.38);
}

.glass-button-cta {
  background: var(--glass-cta);
  color: #ffffff;
  box-shadow: 0 4px 14px 0 rgba(245, 158, 11, 0.36);
}
.glass-button-cta:hover {
  background: var(--glass-cta-hover);
  transform: translateY(-1px);
  box-shadow: 0 6px 20px rgba(234, 88, 12, 0.36);
}

.btn-dark {
  background: #111827;
  color: #ffffff;
  box-shadow: 0 8px 20px rgba(17, 24, 39, 0.18);
}
.btn-dark:hover { background: var(--glass-primary-dark); transform: translateY(-1px); }

.btn-danger {
  background: rgba(254, 242, 242, 0.9);
  border-color: #fecaca;
  color: #dc2626;
}
.btn-danger:hover { background: #dc2626; border-color: #dc2626; color: #ffffff; }

.btn-outline-blue {
  background: #ffffff;
  border-color: #bfdbfe;
  color: #2563eb;
  box-shadow: 0 1px 2px rgba(0,0,0,0.04);
}
.btn-outline-blue:hover { background: #eff6ff; border-color: #93c5fd; }

.btn-sm { padding: 7px 12px; font-size: 12px; border-radius: 10px; }
.btn:disabled, .glass-button:disabled, .glass-button-cta:disabled, .btn-dark:disabled {
  opacity: 0.55; cursor: not-allowed; transform: none;
}
.btn-link { background: none; border: 0; color: var(--glass-primary-dark); font-weight: 700; padding: 0; font-size: 13px; }
.btn-link:hover { text-decoration: underline; }

/* ----------------------------------------------------------- App Layout */
.app-shell {
  min-height: 100vh;
  display: flex;
  position: relative;
}

/* Floating Glass Sidebar matching sidenav.blade.php */
.sidenav {
  position: fixed;
  top: 16px;
  left: 16px;
  bottom: 16px;
  width: 280px;
  display: flex;
  flex-direction: column;
  z-index: 50;
  transition: transform 0.25s cubic-bezier(0.4, 0, 0.2, 1);
}

.sidenav-brand-wrap {
  padding: 22px 22px 10px;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.sidenav-brand {
  display: flex;
  align-items: center;
  gap: 12px;
  background: transparent;
  border: 0;
  padding: 0;
  text-align: left;
}

.sidenav-logo-badge {
  width: 42px;
  height: 42px;
  border-radius: 12px;
  background: linear-gradient(135deg, var(--glass-primary), var(--glass-secondary));
  display: flex;
  align-items: center;
  justify-content: center;
  color: #ffffff;
  font-weight: 800;
  font-size: 18px;
  box-shadow: 0 10px 20px rgba(16, 185, 129, 0.25);
  overflow: hidden;
  padding: 4px;
}

.sidenav-logo-badge img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.sidenav-brand-title { font-weight: 800; color: var(--glass-heading); font-size: 18px; letter-spacing: -0.02em; line-height: 1.1; }
.sidenav-brand-sub { font-size: 10px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.14em; font-weight: 700; margin-top: 2px; }

.sidenav-sep {
  height: 1px;
  border: 0;
  margin: 10px 22px;
  background: linear-gradient(90deg, transparent, rgba(209, 213, 219, 0.9), transparent);
}

.sidenav-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 8px 16px 16px;
}

.sidenav-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.sidenav-section-label {
  margin: 20px 0 6px;
  padding: 0 14px;
  font-size: 11px;
  font-weight: 800;
  color: var(--muted-light);
  text-transform: uppercase;
  letter-spacing: 0.14em;
}

.sidenav-link {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-radius: 12px;
  border: 0;
  background: transparent;
  color: #4b5563;
  font-size: 14px;
  font-weight: 500;
  text-align: left;
  transition: all 0.2s ease;
}

.sidenav-link:hover {
  background: rgba(243, 244, 246, 0.65);
  color: #111827;
}

.sidenav-link.active {
  background: rgba(16, 185, 129, 0.12);
  color: var(--glass-primary-dark);
  font-weight: 700;
  box-shadow: 0 1px 3px rgba(16, 185, 129, 0.1);
}

.sidenav-icon {
  width: 34px;
  height: 34px;
  border-radius: 10px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: rgba(255, 255, 255, 0.65);
  color: #9ca3af;
  box-shadow: 0 1px 2px rgba(0,0,0,0.05);
  transition: all 0.2s ease;
  flex-shrink: 0;
}

.sidenav-link:hover .sidenav-icon { color: var(--glass-primary); }
.sidenav-link.active .sidenav-icon {
  background: var(--glass-primary);
  color: #ffffff;
  box-shadow: 0 6px 14px rgba(16, 185, 129, 0.28);
}

.sidenav-dot {
  margin-left: auto;
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--glass-primary);
}

.sidenav-logout:hover {
  background: rgba(254, 226, 226, 0.55);
  color: #dc2626;
}
.sidenav-logout:hover .sidenav-icon { color: #ef4444; }

.sidenav-close-btn {
  display: none;
  width: 34px;
  height: 34px;
  border-radius: 10px;
  border: 1px solid rgba(229, 231, 235, 0.9);
  background: rgba(255, 255, 255, 0.8);
  color: #4b5563;
  align-items: center;
  justify-content: center;
}

.sidenav-backdrop {
  display: none;
  position: fixed;
  inset: 0;
  background: rgba(17, 24, 39, 0.45);
  backdrop-filter: blur(4px);
  z-index: 40;
}

/* Main Workspace Wrapper */
.main-wrap {
  flex: 1;
  min-width: 0;
  margin-left: 312px;
  padding: 16px 24px 24px 0;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

/* Floating Glass Top Navbar */
.topbar-glass {
  z-index: 30;
  padding: 14px 22px;
  margin-bottom: 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.topbar-left { display: flex; align-items: center; gap: 14px; min-width: 0; }
.topbar-menu-btn {
  display: none;
  width: 40px;
  height: 40px;
  border-radius: 10px;
  border: 0;
  background: rgba(243, 244, 246, 0.85);
  color: #4b5563;
  align-items: center;
  justify-content: center;
}
.topbar-menu-btn:hover { background: #e5e7eb; }

.topbar-title { font-size: 20px; font-weight: 800; color: var(--glass-heading); margin: 0; line-height: 1.2; letter-spacing: -0.02em; }
.topbar-sub { font-size: 12px; color: var(--muted); margin: 2px 0 0; }

.topbar-right { display: flex; align-items: center; gap: 12px; position: relative; }

.date-chip {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 7px 12px;
  background: rgba(255, 255, 255, 0.6);
  border: 1px solid rgba(229, 231, 235, 0.85);
  border-radius: 10px;
  font-size: 12px;
  font-weight: 600;
  color: #4b5563;
  white-space: nowrap;
}

.profile-trigger {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  background: rgba(255, 255, 255, 0.7);
  border: 1px solid rgba(229, 231, 235, 0.9);
  border-radius: 999px;
  padding: 5px 14px 5px 6px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.05);
  transition: all 0.2s ease;
}
.profile-trigger:hover { background: #ffffff; box-shadow: 0 4px 10px rgba(0,0,0,0.07); }

.avatar-sm {
  width: 34px;
  height: 34px;
  border-radius: 999px;
  background: linear-gradient(135deg, var(--glass-primary), var(--glass-secondary));
  color: #ffffff;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 800;
  font-size: 12px;
  flex-shrink: 0;
  object-fit: cover;
}

.profile-meta { display: flex; flex-direction: column; align-items: flex-start; text-align: left; }
.profile-name { font-size: 13px; font-weight: 700; color: #374151; line-height: 1.1; }
.profile-role { font-size: 10px; color: var(--muted-light); font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; margin-top: 2px; }

.dropdown-backdrop {
  position: fixed;
  inset: 0;
  z-index: 35;
  background: transparent;
}

.profile-dropdown {
  position: absolute;
  right: 0;
  top: calc(100% + 10px);
  width: 240px;
  background: #ffffff;
  border-radius: 14px;
  border: 1px solid rgba(229, 231, 235, 0.9);
  box-shadow: 0 20px 40px rgba(15, 23, 42, 0.14);
  overflow: hidden;
  z-index: 45;
  animation: fadeIn 0.18s ease-out;
}
.dropdown-head { padding: 12px 14px; border-bottom: 1px solid #f3f4f6; }
.dropdown-head-name { font-size: 13px; font-weight: 700; color: #111827; margin: 0; }
.dropdown-head-sub { font-size: 12px; color: var(--muted); margin: 2px 0 0; }
.dropdown-body { padding: 6px; }
.dropdown-foot { padding: 6px; border-top: 1px solid #f3f4f6; }
.dropdown-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 9px 12px;
  border-radius: 10px;
  border: 0;
  background: transparent;
  font-size: 13px;
  font-weight: 600;
  color: #1f2937;
  text-align: left;
}
.dropdown-item:hover { background: #f3f4f6; color: var(--glass-primary-dark); }
.dropdown-item-danger { color: #b91c1c; }
.dropdown-item-danger:hover { background: #fef2f2; color: #dc2626; }

.content-body { flex: 1; }

.soft-footer {
  margin-top: 28px;
  padding: 8px 0;
  text-align: center;
  font-size: 12px;
  color: var(--muted-light);
}

/* ----------------------------------------------------------- Dashboard */
.hero-card {
  padding: 30px;
  margin-bottom: 24px;
  overflow: hidden;
}

.hero-grid {
  display: grid;
  grid-template-columns: 1.15fr 0.85fr;
  gap: 28px;
  align-items: center;
  position: relative;
  z-index: 2;
}

.hero-pill {
  display: inline-block;
  padding: 4px 12px;
  border-radius: 999px;
  background: rgba(16, 185, 129, 0.12);
  color: var(--glass-primary-dark);
  border: 1px solid rgba(16, 185, 129, 0.22);
  font-size: 12px;
  font-weight: 700;
  margin-bottom: 14px;
}

.hero-title {
  font-size: 32px;
  font-weight: 800;
  color: var(--glass-heading);
  margin: 0 0 12px;
  line-height: 1.15;
  letter-spacing: -0.03em;
}

.hero-desc {
  font-size: 15px;
  color: #4b5563;
  margin: 0 0 22px;
  line-height: 1.65;
  max-width: 520px;
}

.hero-visual {
  position: relative;
  min-height: 210px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 14px;
}

.hero-blob {
  position: absolute;
  width: 240px;
  height: 240px;
  border-radius: 999px;
  background: rgba(59, 130, 246, 0.16);
  filter: blur(42px);
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.hero-float-card {
  position: relative;
  padding: 16px 18px;
  border-radius: 16px;
  max-width: 290px;
}
.hero-float-top { align-self: flex-end; transform: rotate(1.5deg); }
.hero-float-bottom { align-self: flex-start; transform: rotate(-1.5deg); }

.float-head { display: flex; align-items: center; gap: 12px; margin-bottom: 8px; }
.float-icon {
  width: 38px; height: 38px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.float-icon-orange { background: #ffedd5; color: #ea580c; }
.float-icon-red { background: #fee2e2; color: #dc2626; }
.float-title { font-size: 13px; font-weight: 700; color: var(--glass-heading); margin: 0; }
.float-sub { font-size: 11px; color: var(--muted); }
.float-body { font-size: 13px; color: #4b5563; margin: 0; }

/* 4-column Stat Cards */
.stat-grid-4 {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 20px;
  margin-bottom: 24px;
}

.stat-card {
  padding: 22px;
  display: flex;
  flex-direction: column;
  min-height: 142px;
  text-align: left;
  width: 100%;
}
.stat-card-btn { cursor: pointer; }

.stat-top {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  margin-bottom: 14px;
}

.stat-label {
  font-size: 12px;
  font-weight: 700;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.06em;
  margin: 0 0 4px;
}

.stat-value {
  font-size: 26px;
  font-weight: 800;
  color: var(--glass-heading);
  margin: 0;
  letter-spacing: -0.02em;
}

.stat-icon-box {
  width: 46px;
  height: 46px;
  border-radius: 12px;
  background: linear-gradient(135deg, var(--glass-primary), var(--glass-secondary));
  color: #ffffff;
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 10px 18px rgba(16, 185, 129, 0.25);
  flex-shrink: 0;
}

.stat-foot {
  margin-top: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: #4b5563;
}
.stat-trend-ok { color: #059669; font-weight: 700; }
.stat-trend-danger { color: #dc2626; font-weight: 700; }
.stat-trend-info { color: #2563eb; font-weight: 700; }

/* Charts */
.chart-grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 20px;
  margin-bottom: 24px;
}

.chart-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 18px;
}
.chart-icon-pill {
  width: 38px;
  height: 38px;
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
}
.pill-emerald { background: #ecfdf5; color: #059669; }
.pill-blue { background: #eff6ff; color: #2563eb; }
.pill-red { background: #fef2f2; color: #dc2626; }
.pill-amber { background: #fffbeb; color: #d97706; }
.pill-dark { background: #1f2937; color: #ffffff; }

.svg-chart-wrap { width: 100%; height: 220px; }
.chart-legend { display: flex; justify-content: center; gap: 18px; margin-top: 8px; font-size: 12px; color: #4b5563; font-weight: 600; }
.legend-item { display: inline-flex; align-items: center; gap: 6px; }
.legend-swatch { width: 10px; height: 10px; border-radius: 3px; display: inline-block; }

.cta-card {
  margin-top: 24px;
  padding: 32px 24px;
  text-align: center;
  overflow: hidden;
}
.cta-card-title { font-size: 22px; font-weight: 800; color: var(--glass-heading); margin: 0 0 10px; }
.cta-card-desc { font-size: 14px; color: #4b5563; max-width: 580px; margin: 0 auto 20px; }

/* --------------------------------------------------------------- Tables */
.table-scroll {
  overflow-x: auto;
  border-radius: 12px;
  border: 1px solid rgba(229, 231, 235, 0.7);
  background: rgba(255, 255, 255, 0.45);
}

.glass-table {
  width: 100%;
  border-collapse: separate;
  border-spacing: 0;
  font-size: 13.5px;
}

.glass-table thead th {
  position: sticky;
  top: 0;
  z-index: 2;
  padding: 13px 16px;
  font-weight: 700;
  text-transform: uppercase;
  font-size: 11.5px;
  letter-spacing: 0.06em;
  color: var(--glass-text-muted);
  background: rgba(248, 250, 252, 0.85);
  backdrop-filter: blur(8px);
  border-bottom: 1px solid rgba(0, 0, 0, 0.06);
  text-align: left;
  white-space: nowrap;
}

.glass-table tbody td {
  padding: 13px 16px;
  border-bottom: 1px solid rgba(0, 0, 0, 0.04);
  vertical-align: middle;
}

.glass-table tbody tr:last-child td { border-bottom: none; }
.glass-table tbody tr:hover td { background-color: rgba(255, 255, 255, 0.65); }

.cell-main { font-weight: 700; color: var(--glass-heading); }
.cell-sub { color: var(--muted); font-size: 12px; margin-top: 2px; }
.cell-link {
  background: none; border: 0; padding: 0;
  font-weight: 700; color: var(--glass-primary-dark); text-align: left;
}
.cell-link:hover { text-decoration: underline; }
.row-actions { display: flex; gap: 6px; justify-content: flex-end; align-items: center; }

/* --------------------------------------------------------------- Badges */
.badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  border-radius: 999px;
  padding: 3px 10px;
  font-size: 11.5px;
  font-weight: 700;
  white-space: nowrap;
}
.badge-danger { background: var(--danger-soft); color: var(--danger-ink); }
.badge-ok { background: var(--success-soft); color: var(--success-ink); }
.badge-warn { background: var(--warning-soft); color: var(--warning-ink); }
.badge-info { background: var(--info-soft); color: var(--info-ink); }
.badge-emerald { background: var(--glass-primary); color: #ffffff; }

.count-pill {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 26px;
  height: 24px;
  padding: 0 8px;
  border-radius: 999px;
  font-size: 12px;
  font-weight: 700;
}
.count-pill-red { background: var(--danger-soft); color: #dc2626; }
.count-pill-green { background: var(--success-soft); color: #16a34a; }

/* Toggle Switch matching puskesmas/kaders.blade.php */
.pill-toggle {
  position: relative;
  display: inline-flex;
  align-items: center;
  width: 44px;
  height: 24px;
  border-radius: 999px;
  border: 0;
  padding: 0;
  background: #d1d5db;
  transition: background-color 0.2s ease;
}
.pill-toggle.is-on { background: var(--glass-primary); }
.pill-toggle:disabled { opacity: 0.55; cursor: not-allowed; }
.pill-toggle-knob {
  width: 18px;
  height: 18px;
  border-radius: 999px;
  background: #ffffff;
  box-shadow: 0 1px 3px rgba(0,0,0,0.2);
  transform: translateX(3px);
  transition: transform 0.2s ease;
}
.pill-toggle.is-on .pill-toggle-knob { transform: translateX(23px); }

/* --------------------------------------------------------------- Toolbar & Forms */
.toolbar { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
.toolbar .spacer { flex: 1; }

.search-wrap { position: relative; min-width: 240px; }
.search-wrap input { padding-left: 36px; }
.search-icon {
  position: absolute;
  left: 12px;
  top: 50%;
  transform: translateY(-50%);
  color: var(--muted-light);
  pointer-events: none;
  display: inline-flex;
}

.form-grid { display: grid; grid-template-columns: repeat(12, minmax(0, 1fr)); gap: 16px; }
.field { display: flex; flex-direction: column; gap: 6px; }
.span-2 { grid-column: span 2; }
.span-3 { grid-column: span 3; }
.span-4 { grid-column: span 4; }
.span-5 { grid-column: span 5; }
.span-6 { grid-column: span 6; }
.span-7 { grid-column: span 7; }
.span-8 { grid-column: span 8; }
.span-12 { grid-column: span 12; }

label { font-size: 13px; font-weight: 600; color: #374151; }
.hint { font-size: 12px; color: var(--muted); }

input, select, textarea {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid #e5e7eb;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.72);
  color: #111827;
  outline: none;
  transition: border-color 0.2s ease, box-shadow 0.2s ease, background-color 0.2s ease;
}
input:focus, select:focus, textarea:focus {
  background: #ffffff;
  border-color: var(--glass-primary);
  box-shadow: 0 0 0 3px rgba(16, 185, 129, 0.16);
}
input[readonly] { background: rgba(243, 244, 246, 0.7); color: #6b7280; cursor: not-allowed; }
textarea { min-height: 88px; resize: vertical; }

.checkline { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: #4b5563; cursor: pointer; margin-top: 4px; }
.checkline input { width: 16px; height: 16px; accent-color: var(--glass-primary); }

.divider { height: 1px; background: rgba(229, 231, 235, 0.75); margin: 24px 0; border: 0; }

.section-header-row { display: flex; align-items: center; gap: 10px; margin-bottom: 16px; }
.section-badge-a, .section-badge-1, .section-badge-2 {
  width: 32px; height: 32px; border-radius: 999px;
  display: inline-flex; align-items: center; justify-content: center;
  font-weight: 800; font-size: 13px; flex-shrink: 0;
}
.section-badge-a { background: var(--glass-primary); color: #ffffff; }
.section-badge-1 { background: #dbeafe; color: #1e40af; }
.section-badge-2 { background: #fef3c7; color: #92400e; }
.section-header-text { font-size: 15px; font-weight: 700; color: var(--glass-heading); }

.q-row {
  padding: 14px 16px;
  border: 1px solid rgba(255, 255, 255, 0.8);
  background: rgba(255, 255, 255, 0.55);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.q-label { font-weight: 600; font-size: 13.5px; color: #1f2937; }
.q-options { display: flex; gap: 14px; }
.radio-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid transparent;
  font-weight: 600;
  font-size: 13px;
  color: #374151;
  cursor: pointer;
}
.radio-pill:hover { background: rgba(255, 255, 255, 0.8); border-color: #e5e7eb; }
.radio-pill input { width: 16px; height: 16px; accent-color: var(--glass-primary); }

/* ----------------------------------------------------------- Alerts & Empty */
.alert {
  border-radius: 12px;
  padding: 12px 16px;
  margin-bottom: 18px;
  font-size: 13.5px;
  border: 1px solid transparent;
  display: flex;
  align-items: flex-start;
  gap: 10px;
}
.alert-error { background: #fef2f2; border-color: #fecaca; color: #991b1b; }
.alert-ok { background: #ecfdf5; border-color: #a7f3d0; color: #065f46; }
.alert-warn { background: #fffbeb; border-color: #fde68a; color: #92400e; }
.alert-info { background: #f0fdf4; border-color: #bbf7d0; color: #166534; }

.empty { text-align: center; color: var(--muted); padding: 40px 16px; }
.empty-icon {
  width: 56px; height: 56px; border-radius: 999px;
  background: #f3f4f6; color: #9ca3af;
  display: flex; align-items: center; justify-content: center;
  margin: 0 auto 12px;
}

.spinner {
  width: 28px; height: 28px; margin: 0 auto 10px;
  border-radius: 999px;
  border: 3px solid rgba(16, 185, 129, 0.2);
  border-top-color: var(--glass-primary);
  animation: spin 0.75s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
@keyframes fadeIn { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: translateY(0); } }

/* -------------------------------------------------------- Login Split Screen */
.login-split {
  min-height: 100vh;
  display: flex;
  background: #ffffff;
}

.login-art {
  width: 50%;
  background: #ecfdf5;
  position: relative;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 48px;
}

.login-orb-top {
  position: absolute; top: -80px; right: -80px; width: 380px; height: 380px;
  border-radius: 999px; background: rgba(16, 185, 129, 0.14); filter: blur(55px); pointer-events: none;
}
.login-orb-bottom {
  position: absolute; bottom: -80px; left: -80px; width: 320px; height: 320px;
  border-radius: 999px; background: rgba(59, 130, 246, 0.12); filter: blur(55px); pointer-events: none;
}

.login-art-inner { position: relative; z-index: 2; max-width: 460px; }
.login-brand-row { display: inline-flex; align-items: center; gap: 12px; margin-bottom: 28px; }
.login-logo { height: 42px; width: auto; object-fit: contain; }
.login-brand-name { font-size: 24px; font-weight: 800; color: #111827; letter-spacing: -0.02em; }
.login-headline { font-size: 44px; font-weight: 800; color: #111827; line-height: 1.12; margin: 0 0 20px; letter-spacing: -0.03em; }
.login-headline span { color: var(--glass-primary-dark); }
.login-copy { font-size: 16px; color: #4b5563; line-height: 1.65; margin: 0 0 28px; }
.login-trust { display: flex; align-items: center; gap: 22px; font-size: 14px; font-weight: 600; color: #6b7280; }
.login-trust-item { display: inline-flex; align-items: center; gap: 8px; }
.login-trust-icon { color: var(--glass-primary); display: inline-flex; }

.login-form-pane {
  width: 50%;
  background: #ffffff;
  display: flex;
  flex-direction: column;
  justify-content: center;
  padding: 36px 48px;
}

.login-form-box { max-width: 420px; width: 100%; margin: 0 auto; }
.login-mobile-brand { display: none; align-items: center; gap: 10px; margin-bottom: 24px; }
.login-welcome { font-size: 30px; font-weight: 800; color: #111827; margin: 0 0 6px; letter-spacing: -0.02em; }
.login-sub { font-size: 14px; color: var(--muted); margin: 0 0 26px; }

.input-icon-wrap { position: relative; }
.input-leading-icon {
  position: absolute; left: 14px; top: 50%; transform: translateY(-50%);
  color: #9ca3af; pointer-events: none; display: inline-flex;
}
.input-has-leading { padding-left: 40px; background: #f9fafb; padding-top: 12px; padding-bottom: 12px; border-radius: 12px; }
.input-has-trailing { padding-right: 44px; background: #f9fafb; padding-top: 12px; padding-bottom: 12px; border-radius: 12px; }
.input-trailing-btn {
  position: absolute; right: 8px; top: 50%; transform: translateY(-50%);
  background: transparent; border: 0; color: #9ca3af; padding: 6px; border-radius: 8px;
  display: inline-flex; align-items: center; justify-content: center;
}
.input-trailing-btn:hover { color: #4b5563; }

.login-foot {
  margin-top: 24px; padding-top: 18px; border-top: 1px solid #f3f4f6;
  text-align: center; font-size: 12.5px; color: var(--muted); line-height: 1.6;
}

/* Setup / Boot Fallback */
.auth-wrap {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}
.auth-card { width: 100%; max-width: 440px; padding: 30px; }
.auth-brand { display: flex; align-items: center; gap: 12px; margin-bottom: 22px; }
.auth-logo-img { width: 42px; height: 42px; object-fit: contain; }
.auth-title { font-size: 22px; font-weight: 800; margin: 0; color: var(--glass-heading); }
.auth-sub { color: var(--muted); font-size: 13px; margin: 2px 0 0; }
.auth-form { display: flex; flex-direction: column; gap: 14px; }
.auth-foot { margin-top: 16px; font-size: 12px; color: var(--muted); text-align: center; }

/* ----------------------------------------------------- Materials & Flipbook */
.sb-stage {
  position: relative;
  perspective: 3600px;
  perspective-origin: 50% 50%;
  overflow: visible;
  touch-action: pan-y;
  user-select: none;
  -webkit-user-select: none;
}
.flip-stage.is-fullscreen .sb-stage {
  touch-action: none;
}
.sb-book {
  position: relative;
  transform-style: preserve-3d;
  -webkit-transform-style: preserve-3d;
  overflow: visible;
  will-change: transform;
}
.sb-page,
.sb-leaf {
  position: absolute;
  top: 0;
  height: 100%;
  box-sizing: border-box;
}
.sb-page {
  width: 50%;
  background: #ffffff;
  overflow: hidden;
  box-shadow: 0 18px 42px rgba(0, 0, 0, 0.45);
  z-index: 1;
}
.sb-left {
  left: 0;
  border-radius: 8px 0 0 8px;
}
.sb-right {
  left: 50%;
  border-radius: 0 8px 8px 0;
}
.sb-right.is-solo {
  left: 0;
  width: 100%;
  border-radius: 8px;
}
.sb-shadow {
  position: absolute;
  top: 0;
  width: 50%;
  height: 100%;
  background: #020617;
  opacity: 0;
  pointer-events: none;
  z-index: 5;
}
.sb-shadow-left {
  left: 0;
  border-radius: 8px 0 0 8px;
}
.sb-shadow-right {
  left: 50%;
  border-radius: 0 8px 8px 0;
}
.sb-stage.is-single .sb-shadow-right {
  left: 0;
  width: 100%;
  border-radius: 8px;
}
.sb-spine {
  position: absolute;
  top: 0;
  bottom: 0;
  left: 50%;
  width: 30px;
  margin-left: -15px;
  background: linear-gradient(
    90deg,
    rgba(15, 23, 42, 0) 0%,
    rgba(15, 23, 42, 0.22) 48%,
    rgba(15, 23, 42, 0.34) 50%,
    rgba(15, 23, 42, 0.22) 52%,
    rgba(15, 23, 42, 0) 100%
  );
  pointer-events: none;
  z-index: 10;
}
.sb-leaf {
  left: 50%;
  width: 50%;
  transform-origin: left center;
  transform-style: preserve-3d;
  -webkit-transform-style: preserve-3d;
  will-change: transform, opacity;
  pointer-events: none;
  z-index: 30;
  display: none;
}
.sb-leaf.is-solo {
  left: 0;
  width: 100%;
}
.sb-face {
  position: absolute;
  inset: 0;
  background: #ffffff;
  overflow: hidden;
  backface-visibility: hidden;
  -webkit-backface-visibility: hidden;
  box-shadow: 0 18px 42px rgba(0, 0, 0, 0.36);
}
.sb-front {
  transform: rotateY(0deg);
  border-radius: 0 8px 8px 0;
}
.sb-leaf.is-solo .sb-front {
  border-radius: 8px;
}
.sb-back {
  transform: rotateY(180deg);
  border-radius: 8px 0 0 8px;
}
.sb-shade {
  position: absolute;
  inset: 0;
  background: linear-gradient(90deg, rgba(15, 23, 42, 0.45), rgba(15, 23, 42, 0.14));
  opacity: 0;
  pointer-events: none;
}
.sb-back .sb-shade {
  background: linear-gradient(270deg, rgba(15, 23, 42, 0.45), rgba(15, 23, 42, 0.14));
}
.sb-page img,
.sb-face img {
  width: 100%;
  height: 100%;
  object-fit: contain;
  display: block;
  pointer-events: none;
  user-select: none;
  -webkit-user-drag: none;
}
.sb-left::after,
.sb-back::after {
  content: "";
  position: absolute;
  inset: 0;
  box-shadow: inset -14px 0 22px -16px rgba(15, 23, 42, 0.34);
  pointer-events: none;
}
.sb-right:not(.is-solo)::after,
.sb-leaf:not(.is-solo) .sb-front::after {
  content: "";
  position: absolute;
  inset: 0;
  box-shadow: inset 14px 0 22px -16px rgba(15, 23, 42, 0.34);
  pointer-events: none;
}
.sb-num {
  position: absolute;
  bottom: 6px;
  right: 8px;
  background: rgba(15, 23, 42, 0.76);
  color: #f9fafb;
  font-size: 10px;
  font-weight: 700;
  padding: 2px 8px;
  border-radius: 999px;
  pointer-events: none;
}
.sb-left .sb-num,
.sb-back .sb-num {
  right: auto;
  left: 8px;
}

.flip-stage {
  background: radial-gradient(circle at 50% 35%, #272b36 0%, #16181f 75%);
  border-radius: 16px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  overflow: hidden;
  box-shadow: 0 22px 50px rgba(15, 23, 42, 0.34);
  margin-bottom: 24px;
  display: flex;
  flex-direction: column;
  outline: none;
}

body.flipbook-fs-open {
  overflow: hidden !important;
}
body.flipbook-fs-open .sidenav,
body.flipbook-fs-open .sidenav-backdrop,
body.flipbook-fs-open .topbar-glass,
body.flipbook-fs-open .soft-footer,
body.flipbook-fs-open .bottom-nav,
body.flipbook-fs-open .mobile-sheet,
body.flipbook-fs-open .mobile-sheet-backdrop {
  display: none !important;
}

.flip-stage.is-fullscreen {
  position: fixed;
  inset: 0;
  z-index: 2147483647;
  width: 100vw;
  height: 100vh;
  margin: 0;
  padding: 0;
  border: 0;
  border-radius: 0;
  background: #0b0d12;
  box-shadow: none;
}
.flip-stage.is-fullscreen .flip-pill-wrap,
.flip-stage.is-fullscreen .flip-thumbs {
  display: none !important;
}

.flip-fs-close-btn {
  position: fixed;
  top: max(14px, env(safe-area-inset-top));
  right: max(14px, env(safe-area-inset-right));
  z-index: 2147483647;
  width: 44px;
  height: 44px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.22);
  background: rgba(15, 23, 42, 0.72);
  color: #ffffff;
  backdrop-filter: blur(8px);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
  transition: background-color 0.15s ease, transform 0.15s ease;
}
.flip-fs-close-btn:hover {
  background: rgba(239, 68, 68, 0.88);
  transform: scale(1.05);
}

.flip-pill-wrap {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 12px 16px;
  background: rgba(15, 23, 42, 0.7);
  backdrop-filter: blur(12px);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  color: #f3f4f6;
}
.flip-pill-bar {
  background: rgba(255, 255, 255, 0.96);
  color: #1f2937;
  border-radius: 999px;
  padding: 5px 12px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  box-shadow: 0 10px 24px rgba(0, 0, 0, 0.28);
}
.flip-pill-btn {
  width: 30px;
  height: 30px;
  border-radius: 999px;
  border: 0;
  background: transparent;
  color: #374151;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-weight: 800;
  font-size: 14px;
  transition: background-color 0.15s ease, color 0.15s ease;
}
.flip-pill-btn:hover:not(:disabled) { background: #ecfdf5; color: #059669; }
.flip-pill-btn:disabled { opacity: 0.3; cursor: default; }
.flip-pill-chip {
  border: 1px solid #d1d5db;
  background: #f9fafb;
  color: #374151;
  border-radius: 999px;
  padding: 4px 10px;
  font-size: 11px;
  font-weight: 700;
}
.flip-pill-chip.active {
  background: #ecfdf5;
  border-color: var(--glass-primary);
  color: var(--glass-primary-dark);
}
.flip-pill-label {
  font-size: 12px;
  font-weight: 800;
  color: #111827;
  padding: 0 4px;
  white-space: nowrap;
}
.flip-pill-zoom {
  font-size: 11px;
  font-weight: 800;
  color: #059669;
  background: #ecfdf5;
  padding: 2px 8px;
  border-radius: 999px;
}
.flip-pill-sep { width: 1px; height: 18px; background: #e5e7eb; margin: 0 2px; }

.flip-book-viewport {
  flex: 1;
  min-height: 420px;
  padding: 24px 18px;
  display: flex;
  justify-content: center;
  align-items: center;
  overflow: hidden;
  user-select: none;
}
.flip-book-viewport.is-zoomed {
  overflow: auto;
}
.flip-stage.is-fullscreen .flip-book-viewport {
  width: 100vw;
  height: 100vh;
  min-height: 0;
  padding: max(14px, env(safe-area-inset-top)) max(14px, env(safe-area-inset-right)) max(14px, env(safe-area-inset-bottom)) max(14px, env(safe-area-inset-left));
  overflow: hidden;
  box-sizing: border-box;
}

.flip-zoom-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transform-origin: center center;
  transition: transform 0.2s ease;
}
.flip-mount {
  display: flex;
  align-items: center;
  justify-content: center;
}

.flip-thumbs {
  display: flex;
  gap: 10px;
  overflow-x: auto;
  padding: 12px 16px;
  background: rgba(0, 0, 0, 0.34);
  border-top: 1px solid rgba(255, 255, 255, 0.08);
}
.flip-thumb-btn {
  position: relative;
  border: 2px solid transparent;
  border-radius: 8px;
  padding: 0;
  background: #111827;
  overflow: hidden;
  width: 88px;
  height: 62px;
  flex-shrink: 0;
  transition: transform 0.15s ease, border-color 0.15s ease;
}
.flip-thumb-btn:hover { transform: translateY(-2px); }
.flip-thumb-btn.active { border-color: var(--glass-primary); box-shadow: 0 0 0 2px rgba(16, 185, 129, 0.35); }
.flip-thumb-btn img { width: 100%; height: 100%; object-fit: cover; display: block; }
.flip-thumb-num {
  position: absolute;
  bottom: 3px;
  right: 4px;
  font-size: 10px;
  font-weight: 800;
  background: rgba(17, 24, 39, 0.78);
  color: #ffffff;
  padding: 1px 5px;
  border-radius: 5px;
}

@media (max-width: 820px) {
  .flip-book-viewport { min-height: 280px; padding: 18px 10px; }
  .flip-pill-wrap { justify-content: center; }
  .flip-pill-bar { flex-wrap: wrap; justify-content: center; border-radius: 18px; padding: 6px 10px; }
  .flip-thumb-btn { width: 74px; height: 52px; }
}

.material-cards-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 20px;
}
.material-card-row { display: flex; align-items: flex-start; gap: 16px; }
.material-tile-icon {
  width: 48px; height: 48px; border-radius: 12px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}

/* ----------------------------------------------------- Screening & Detail */
.stat-mini-grid-4 { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 14px; margin-bottom: 22px; }
.stat-mini-grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin-bottom: 22px; }

.mini-stat { border-radius: 12px; padding: 14px 16px; border: 1px solid transparent; }
.mini-stat-label { font-size: 11px; font-weight: 800; text-transform: uppercase; letter-spacing: 0.05em; margin: 0 0 4px; }
.mini-stat-value { font-size: 22px; font-weight: 800; margin: 0; }

.mini-blue { background: rgba(239, 246, 255, 0.75); border-color: #dbeafe; color: #1e40af; }
.mini-green { background: rgba(240, 253, 244, 0.75); border-color: #dcfce7; color: #166534; }
.mini-amber { background: rgba(255, 251, 235, 0.75); border-color: #fef3c7; color: #92400e; }
.mini-purple { background: rgba(250, 245, 255, 0.75); border-color: #f3e8ff; color: #6b21a8; }
.mini-glass { background: rgba(255, 255, 255, 0.55); border-color: rgba(255, 255, 255, 0.7); color: var(--glass-heading); }

.detail-kv-table {
  width: 100%;
  border-collapse: collapse;
  background: rgba(255, 255, 255, 0.52);
  border: 1px solid rgba(255, 255, 255, 0.75);
  border-radius: 12px;
  overflow: hidden;
  font-size: 13.5px;
}
.detail-kv-table td { padding: 11px 16px; border-bottom: 1px solid rgba(243, 244, 246, 0.9); vertical-align: top; }
.detail-kv-table tr:last-child td { border-bottom: 0; }
.detail-kv-label { width: 32%; font-weight: 600; color: #4b5563; }
.detail-kv-val { color: #111827; }

.qa-card {
  background: rgba(255, 255, 255, 0.52);
  border: 1px solid rgba(255, 255, 255, 0.75);
  border-radius: 12px;
  padding: 16px;
}
.qa-item {
  display: flex; justify-content: space-between; align-items: flex-start; gap: 12px;
  padding: 10px 0; border-bottom: 1px solid rgba(243, 244, 246, 0.9); font-size: 13.5px; color: #374151;
}
.qa-item:first-child { padding-top: 0; }
.qa-item:last-child { padding-bottom: 0; border-bottom: 0; }

.photo-preview {
  max-width: 100%; max-height: 320px; border-radius: 12px;
  border: 1px solid rgba(229, 231, 235, 0.9); object-fit: contain; background: #f9fafb;
}

/* -------------------------------------------------------- Info & Profile */
.grid-2 { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 20px; }
.grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 18px; }

.info-row { display: flex; align-items: flex-start; gap: 12px; }
.info-row + .info-row { margin-top: 16px; }
.info-label { font-size: 11.5px; font-weight: 600; color: var(--muted); margin: 0 0 2px; }
.info-value { font-size: 14px; font-weight: 700; color: var(--glass-heading); margin: 0; }

.benefit-item {
  display: flex; align-items: flex-start; gap: 12px;
  padding: 12px; border-radius: 12px; transition: background-color 0.2s ease;
}
.benefit-item:hover { background: rgba(255, 255, 255, 0.55); }
.benefit-icon {
  width: 40px; height: 40px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}

.profile-avatar-row { display: flex; align-items: center; gap: 16px; margin-bottom: 20px; }
.avatar-lg {
  width: 68px; height: 68px; border-radius: 999px;
  background: linear-gradient(135deg, var(--glass-primary), var(--glass-secondary));
  color: #ffffff;
  display: flex; align-items: center; justify-content: center;
  font-weight: 800; font-size: 22px; flex: 0 0 68px; object-fit: cover;
  border: 2px solid #ffffff;
  box-shadow: 0 6px 16px rgba(16, 185, 129, 0.25);
}

/* ----------------------------------------------------------- Pagination */
.pager-glass {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: 20px;
  padding-top: 16px;
  border-top: 1px solid rgba(229, 231, 235, 0.6);
  font-size: 13px;
  color: var(--muted);
}
.pager-pills { display: flex; align-items: center; gap: 6px; }
.page-pill {
  min-width: 34px; height: 34px; padding: 0 10px;
  border-radius: 10px; border: 1px solid rgba(229, 231, 235, 0.9);
  background: rgba(255, 255, 255, 0.75); color: #374151;
  font-weight: 600; font-size: 12.5px;
  display: inline-flex; align-items: center; justify-content: center;
}
.page-pill:hover:not(:disabled) { background: rgba(16, 185, 129, 0.12); color: var(--glass-primary-dark); }
.page-pill.active { background: var(--glass-primary); border-color: var(--glass-primary); color: #ffffff; }
.page-pill:disabled { opacity: 0.45; cursor: not-allowed; }

/* ----------------------------------------------------- Android Bottom Nav & Mobile System */
.btn-group { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.stat-grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin-bottom: 20px; }
.news-card-main { display: flex; gap: 16px; align-items: flex-start; flex: 1; min-width: 0; }
.news-preview-img {
  width: 220px; max-width: 100%; height: 140px; object-fit: cover;
  border-radius: 12px; border: 1px solid rgba(229, 231, 235, 0.9);
}
.date-filter-input { width: auto; min-width: 142px; }
.filter-select { width: auto; min-width: 155px; }
.topbar-headings { min-width: 0; flex: 1; }
.profile-chevron { display: inline-flex; align-items: center; }

.bottom-nav,
.mobile-sheet-backdrop,
.mobile-sheet,
.mobile-back-btn,
.mobile-brand-chip,
.mobile-card-list {
  display: none;
}

/* ----------------------------------------------------------- Responsive */
@media (max-width: 1100px) {
  .sidenav {
    top: max(16px, env(safe-area-inset-top));
    bottom: max(16px, env(safe-area-inset-bottom));
    transform: translateX(calc(-100% - 24px));
  }
  .sidenav.is-open { transform: translateX(0); }
  .sidenav-close-btn { display: inline-flex; }
  .sidenav-backdrop.is-open { display: block; }
  .main-wrap {
    margin-left: 0;
    padding: max(14px, env(safe-area-inset-top)) max(14px, env(safe-area-inset-right)) max(18px, env(safe-area-inset-bottom)) max(14px, env(safe-area-inset-left));
  }
  .topbar-menu-btn { display: inline-flex; }
  .stat-grid-4 { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .chart-grid-2, .hero-grid, .grid-2, .material-cards-2 { grid-template-columns: 1fr; }
  .stat-mini-grid-4 { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}

@media (max-width: 900px) {
  .sidenav,
  .sidenav-backdrop,
  .topbar-menu-btn,
  .soft-footer {
    display: none !important;
  }

  .main-wrap {
    margin-left: 0;
    padding: 0 0 calc(84px + env(safe-area-inset-bottom));
    min-height: 100vh;
  }

  .content-body {
    padding: 14px 14px 20px;
  }

  .topbar-glass {
    position: sticky;
    top: 0;
    z-index: 60;
    border-radius: 0;
    border: 0;
    border-bottom: 1px solid rgba(16, 185, 129, 0.14);
    background: rgba(255, 255, 255, 0.94);
    box-shadow: 0 2px 12px rgba(15, 23, 42, 0.05);
    margin-bottom: 0;
    padding: max(10px, env(safe-area-inset-top)) 14px 10px;
    gap: 10px;
  }

  .topbar-left { gap: 10px; flex: 1; }
  .mobile-back-btn {
    display: inline-flex;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: #ecfdf5;
    color: var(--glass-primary-dark);
    border: 0;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .mobile-back-btn:active { background: #d1fae5; transform: scale(0.95); }

  .mobile-brand-chip {
    display: inline-flex;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    padding: 4px;
    background: linear-gradient(135deg, var(--glass-primary), var(--glass-secondary));
    border: 0;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    box-shadow: 0 4px 10px rgba(16, 185, 129, 0.28);
  }
  .mobile-brand-chip img { width: 100%; height: 100%; object-fit: contain; }

  .topbar-headings { min-width: 0; overflow: hidden; }
  .topbar-title {
    font-size: 16.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .topbar-sub {
    font-size: 11.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .date-chip,
  .profile-meta,
  .profile-chevron {
    display: none;
  }
  .profile-trigger {
    padding: 3px;
    border-radius: 999px;
    gap: 0;
  }

  .bottom-nav {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 70;
    background: rgba(255, 255, 255, 0.97);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border-top: 1px solid rgba(209, 213, 219, 0.75);
    box-shadow: 0 -6px 24px rgba(15, 23, 42, 0.08);
    padding: 6px 6px max(8px, env(safe-area-inset-bottom));
    gap: 2px;
  }

  .bottom-nav-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 52px;
    border: 0;
    background: transparent;
    color: #64748b;
    padding: 2px;
    gap: 3px;
    transition: color 0.15s ease;
  }
  .bottom-nav-pill {
    width: 48px;
    height: 30px;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background-color 0.2s ease, transform 0.15s ease;
  }
  .bottom-nav-item.active { color: var(--glass-primary-dark); }
  .bottom-nav-item.active .bottom-nav-pill {
    background: rgba(16, 185, 129, 0.16);
    color: var(--glass-primary-dark);
  }
  .bottom-nav-item:active .bottom-nav-pill { transform: scale(0.92); }
  .bottom-nav-label {
    font-size: 10.5px;
    font-weight: 700;
    line-height: 1.1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }

  .mobile-sheet-backdrop {
    display: block;
    position: fixed;
    inset: 0;
    z-index: 80;
    background: rgba(15, 23, 42, 0.48);
    backdrop-filter: blur(4px);
  }
  .mobile-sheet {
    display: flex;
    flex-direction: column;
    gap: 14px;
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 85;
    background: #ffffff;
    border-radius: 24px 24px 0 0;
    padding: 10px 18px calc(20px + env(safe-area-inset-bottom));
    box-shadow: 0 -16px 40px rgba(15, 23, 42, 0.18);
    max-height: 82vh;
    overflow-y: auto;
    animation: sheetUp 0.22s cubic-bezier(0.22, 1, 0.36, 1);
  }
  @keyframes sheetUp {
    from { transform: translateY(100%); }
    to { transform: translateY(0); }
  }
  .mobile-sheet-handle {
    width: 40px;
    height: 4px;
    border-radius: 999px;
    background: #d1d5db;
    margin: 0 auto 2px;
  }
  .mobile-sheet-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-bottom: 12px;
    border-bottom: 1px solid #f1f5f9;
  }
  .mobile-sheet-user { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .mobile-sheet-user-meta { min-width: 0; }
  .mobile-sheet-name {
    font-size: 14px;
    font-weight: 800;
    color: var(--glass-heading);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .mobile-sheet-sub { font-size: 12px; color: var(--muted); }
  .mobile-sheet-close {
    width: 34px;
    height: 34px;
    border-radius: 999px;
    border: 0;
    background: #f1f5f9;
    color: #475569;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .mobile-sheet-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }
  .mobile-sheet-tile {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    padding: 13px;
    border-radius: 16px;
    border: 1px solid #e2e8f0;
    background: #f8fafc;
    color: #1f2937;
    text-align: left;
    transition: transform 0.15s ease, background-color 0.15s ease;
  }
  .mobile-sheet-tile:active { transform: scale(0.97); }
  .mobile-sheet-tile-icon {
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: #ecfdf5;
    color: var(--glass-primary-dark);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .mobile-sheet-tile.active {
    background: #ecfdf5;
    border-color: var(--glass-primary);
    color: var(--glass-primary-dark);
  }
  .mobile-sheet-tile.active .mobile-sheet-tile-icon {
    background: var(--glass-primary);
    color: #ffffff;
  }
  .mobile-sheet-tile.tile-cta {
    background: #fffbeb;
    border-color: #fde68a;
  }
  .mobile-sheet-tile.tile-cta .mobile-sheet-tile-icon {
    background: var(--glass-cta);
    color: #ffffff;
  }
  .mobile-sheet-tile-label { font-size: 13px; font-weight: 700; line-height: 1.2; }
  .mobile-sheet-logout {
    width: 100%;
    padding: 12px 16px;
    border-radius: 14px;
    border: 1px solid #fecaca;
    background: #fef2f2;
    color: #dc2626;
    font-weight: 700;
    font-size: 13.5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }
  .mobile-sheet-logout:active { background: #fee2e2; }
}

@media (max-width: 820px) {
  .login-art { display: none; }
  .login-form-pane {
    width: 100%;
    padding: max(28px, env(safe-area-inset-top)) 22px max(28px, env(safe-area-inset-bottom));
  }
  .auth-wrap {
    padding: max(24px, env(safe-area-inset-top)) 16px max(24px, env(safe-area-inset-bottom));
  }
  .login-mobile-brand { display: flex; }
  .span-3, .span-4, .span-5, .span-6, .span-7, .span-8 { grid-column: span 12; }
  .grid-3, .stat-mini-grid-3 { grid-template-columns: 1fr; }
}

@media (max-width: 760px) {
  .desktop-only-table { display: none !important; }
  .mobile-card-list { display: flex; flex-direction: column; gap: 10px; }
  .mobile-card {
    background: rgba(255, 255, 255, 0.92);
    border: 1px solid rgba(226, 232, 240, 0.95);
    border-radius: 14px;
    padding: 13px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    box-shadow: 0 2px 8px rgba(15, 23, 42, 0.04);
  }
  .mobile-card-tap { width: 100%; text-align: left; }
  .mobile-card-tap:active { transform: scale(0.99); background: #f8fafc; }
  .mobile-card-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }
  .mobile-card-meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    font-size: 12px;
    color: #4b5563;
  }
  .mobile-card-foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding-top: 8px;
    border-top: 1px solid rgba(229, 231, 235, 0.7);
  }

  .glass-card { padding: 16px; border-radius: 16px; }
  .glass-card + .glass-card { margin-top: 14px; }
  .card-head { gap: 10px; margin-bottom: 14px; padding-bottom: 12px; }
  .card-title { font-size: 16px; }
  .card-sub { font-size: 12px; }

  .hero-card { padding: 18px 16px; margin-bottom: 14px; }
  .hero-title { font-size: 22px; }
  .hero-desc { font-size: 13px; margin-bottom: 14px; }
  .hero-visual { min-height: auto; gap: 10px; }
  .hero-blob { display: none; }
  .hero-float-card { max-width: 100%; width: 100%; transform: none !important; padding: 12px 14px; }

  .stat-grid-4 { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-bottom: 14px; }
  .stat-card { padding: 13px; min-height: 108px; }
  .stat-top { margin-bottom: 8px; gap: 8px; }
  .stat-label { font-size: 10.5px; letter-spacing: 0.04em; }
  .stat-value { font-size: 21px; }
  .stat-icon-box { width: 36px; height: 36px; border-radius: 10px; }
  .stat-foot { font-size: 11px; flex-wrap: wrap; gap: 4px; }
  .stat-mini-grid-4 { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; margin-bottom: 14px; }
  .stat-grid-3 { grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; margin-bottom: 14px; }
  .stat-grid-3 .stat-card { padding: 11px; min-height: 86px; }
  .stat-grid-3 .stat-icon-box { display: none; }
  .stat-grid-3 .stat-value { font-size: 19px; }
  .stat-grid-3 .stat-foot { display: none; }

  .chart-grid-2 { gap: 14px; margin-bottom: 14px; }
  .svg-chart-wrap { height: 190px; }
  .hbar-row { grid-template-columns: 88px 1fr 54px; gap: 8px; font-size: 12px; }
  .cta-card { padding: 20px 16px; margin-top: 14px; }
  .cta-card-title { font-size: 18px; }
  .table-scroll { -webkit-overflow-scrolling: touch; }
  .glass-table thead th, .glass-table tbody td { padding: 10px; font-size: 12.5px; }
}

/* --------------------------------------------------- Extra Feature Styles */
.role-card-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

.role-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 6px;
  padding: 12px;
  border-radius: 12px;
  border: 1.5px solid #e5e7eb;
  background: #f9fafb;
  text-align: left;
  transition: all 0.2s ease;
}
.role-card:hover { background: #ffffff; border-color: #a7f3d0; }
.role-card.active {
  background: #ecfdf5;
  border-color: var(--glass-primary);
  box-shadow: 0 4px 12px rgba(16, 185, 129, 0.14);
}
.role-card-icon {
  width: 34px; height: 34px; border-radius: 10px;
  background: #ffffff; color: #6b7280;
  display: flex; align-items: center; justify-content: center;
  border: 1px solid #e5e7eb;
}
.role-card.active .role-card-icon {
  background: var(--glass-primary);
  color: #ffffff;
  border-color: var(--glass-primary);
}
.role-card-title { font-size: 13px; font-weight: 700; color: #111827; }
.role-card-desc { font-size: 11px; color: var(--muted); line-height: 1.3; }

.news-card {
  background: rgba(255, 255, 255, 0.52);
  border: 1px solid rgba(255, 255, 255, 0.78);
  border-radius: 14px;
  padding: 18px;
  display: flex;
  gap: 18px;
  justify-content: space-between;
  align-items: flex-start;
  transition: box-shadow 0.2s ease, background-color 0.2s ease;
}
.news-card:hover { background: rgba(255, 255, 255, 0.78); box-shadow: 0 6px 18px rgba(15, 23, 42, 0.05); }
.news-thumb {
  width: 110px; height: 84px; border-radius: 10px; object-fit: cover; flex-shrink: 0;
  border: 1px solid rgba(229, 231, 235, 0.9); background: #f3f4f6;
}
.news-hero-img {
  width: 100%; max-height: 360px; object-fit: cover; border-radius: 14px;
  border: 1px solid rgba(229, 231, 235, 0.9); margin-bottom: 18px;
}

.rw-chip-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-bottom: 20px;
}
.rw-chip {
  padding: 8px 14px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.65);
  border: 1px solid rgba(229, 231, 235, 0.85);
  font-size: 12.5px;
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.hbar-list { display: flex; flex-direction: column; gap: 10px; }
.hbar-row { display: grid; grid-template-columns: 110px 1fr 64px; align-items: center; gap: 10px; font-size: 12.5px; }
.hbar-label { font-weight: 600; color: #374151; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.hbar-track {
  height: 16px; background: rgba(229, 231, 235, 0.55); border-radius: 999px; overflow: hidden; display: flex;
}
.hbar-fill-sus { background: #EF4444; height: 100%; }
.hbar-fill-ok { background: #10B981; height: 100%; }
.hbar-val { text-align: right; font-weight: 700; color: #374151; font-size: 12px; }

.sort-th-btn {
  display: inline-flex; align-items: center; gap: 5px;
  background: transparent; border: 0; padding: 0;
  font: inherit; color: inherit; text-transform: inherit; letter-spacing: inherit;
}
.sort-th-btn:hover { color: var(--glass-primary-dark); }

@media (max-width: 640px) {
  .role-card-grid { grid-template-columns: 1fr; }
  .news-card { flex-direction: column; }
  .news-card-main { flex-direction: column; gap: 10px; }
  .news-thumb { width: 100%; height: 168px; border-radius: 12px; }
  .news-card .btn-group { width: 100%; }
  .span-2 { grid-column: span 6; }
  .toolbar { gap: 8px; }
  .search-wrap { min-width: 0; width: 100%; flex: 1 1 100%; }
  .date-filter-input, .filter-select { flex: 1 1 calc(50% - 4px); min-width: 0; }
  .q-options { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .radio-pill {
    justify-content: center;
    padding: 10px 12px;
    background: #ffffff;
    border: 1px solid #e5e7eb;
    border-radius: 10px;
  }
  .pager-glass { flex-direction: column; align-items: center; gap: 10px; text-align: center; }
  .profile-avatar-row { flex-direction: column; align-items: flex-start; gap: 12px; }
  .flip-pill-subtitle { display: none; }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
  .hover-lift:hover, .btn-primary:hover, .glass-button:hover, .glass-button-cta:hover { transform: none; }
}

/* ------------------------------------------- Mandatory Update Modal & Channel */
.update-modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 9999;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: max(20px, env(safe-area-inset-top)) 16px max(20px, env(safe-area-inset-bottom));
  background: rgba(6, 78, 59, 0.45);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
}
.update-modal-card {
  width: 100%;
  max-width: 500px;
  max-height: 92vh;
  overflow-y: auto;
  padding: 24px;
  background: rgba(255, 255, 255, 0.94);
  border: 1px solid rgba(255, 255, 255, 0.96);
  box-shadow: 0 24px 60px rgba(6, 78, 59, 0.28);
}
.update-modal-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}
.update-modal-brand {
  display: flex;
  align-items: center;
  gap: 12px;
}
.update-modal-logo {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  object-fit: cover;
  border: 1px solid rgba(16, 185, 129, 0.25);
  box-shadow: 0 6px 14px rgba(16, 185, 129, 0.18);
}
.update-modal-kicker {
  font-size: 11px;
  font-weight: 800;
  letter-spacing: 0.08em;
  color: var(--glass-primary-dark);
}
.update-modal-title {
  margin: 2px 0 0;
  font-size: 19px;
  font-weight: 800;
  color: var(--glass-heading);
}
.update-ver-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin-bottom: 14px;
}
.update-ver-pill {
  padding: 4px 10px;
  border-radius: 999px;
  font-size: 12.5px;
  font-weight: 700;
}
.update-ver-pill.is-old {
  background: #f3f4f6;
  color: #4b5563;
}
.update-ver-pill.is-new {
  background: #ecfdf5;
  color: #047857;
  border: 1px solid #a7f3d0;
}
.update-ver-arrow {
  color: #6b7280;
  display: inline-flex;
  align-items: center;
}
.update-platform-tag {
  margin-left: auto;
  font-size: 12px;
  color: var(--muted);
  font-weight: 600;
}
.update-modal-desc {
  margin: 0 0 14px;
  font-size: 13.5px;
  line-height: 1.5;
  color: #374151;
}
.update-notes-box {
  background: rgba(240, 253, 244, 0.72);
  border: 1px solid rgba(167, 243, 208, 0.85);
  border-radius: 12px;
  padding: 12px 14px;
  margin-bottom: 16px;
}
.update-notes-title {
  font-size: 12px;
  font-weight: 700;
  color: #065f46;
  margin-bottom: 6px;
}
.update-notes-body {
  margin: 0;
  font-family: inherit;
  font-size: 12.5px;
  line-height: 1.5;
  color: #1f2937;
  white-space: pre-wrap;
  max-height: 140px;
  overflow-y: auto;
}
.update-progress-wrap {
  margin-bottom: 16px;
}
.update-progress-meta {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  font-size: 12px;
  font-weight: 600;
  color: #065f46;
  margin-bottom: 6px;
}
.update-progress-track {
  height: 10px;
  border-radius: 999px;
  background: #e5e7eb;
  overflow: hidden;
}
.update-progress-fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, #10b981, #059669);
  transition: width 0.15s ease;
}
.update-modal-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
.update-modal-actions .glass-button-cta {
  flex: 1 1 200px;
  justify-content: center;
}
.update-fallback-wrap {
  margin-top: 12px;
  text-align: center;
}
.update-fallback-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: transparent;
  border: 0;
  color: #047857;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
  padding: 4px 8px;
}
.update-fallback-link:hover {
  text-decoration: underline;
}

.channel-row {
  display: flex;
  flex-wrap: wrap;
  align-items: stretch;
  justify-content: space-between;
  gap: 14px;
}
.channel-switch {
  flex: 1 1 420px;
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}
.channel-btn {
  text-align: left;
  padding: 12px 14px;
  border-radius: 12px;
  border: 1.5px solid #e5e7eb;
  background: rgba(255, 255, 255, 0.72);
  cursor: pointer;
  transition: all 0.2s ease;
}
.channel-btn:hover {
  border-color: #a7f3d0;
  background: #ffffff;
}
.channel-btn.active {
  border-color: var(--glass-primary);
  background: #ecfdf5;
  box-shadow: 0 4px 12px rgba(16, 185, 129, 0.14);
}
.channel-btn-title {
  font-size: 13.5px;
  font-weight: 700;
  color: #111827;
  margin-bottom: 3px;
}
.channel-btn-sub {
  font-size: 12px;
  color: var(--muted);
  line-height: 1.35;
}
@media (max-width: 640px) {
  .channel-switch { grid-template-columns: 1fr; }
  .update-modal-card { padding: 18px; }
  .update-platform-tag { margin-left: 0; width: 100%; }
}

/* --------------------------------------- Pull-to-Refresh (AirDrop Liquid) & SweetAlert2 Modals */
#situba-ptr-drop {
  position: fixed;
  top: env(safe-area-inset-top);
  left: 50%;
  width: 140px;
  height: 130px;
  transform: translateX(-50%);
  z-index: 9400;
  pointer-events: none;
  opacity: 0;
  transition: opacity 0.2s ease;
}
#situba-ptr-drop.is-visible {
  transition: none;
}
#situba-ptr-drop.is-refreshing {
  transition: opacity 0.22s ease;
}
#situba-ptr-svg {
  display: block;
  overflow: visible;
  filter: drop-shadow(0 8px 18px rgba(5, 150, 105, 0.28));
}
.ptr-drop-path {
  transition: opacity 0.22s ease;
}
.ptr-orb {
  position: absolute;
  left: 50%;
  top: 24px;
  width: 44px;
  height: 44px;
  border-radius: 999px;
  transform: translate(-50%, -50%) scale(0.8);
  display: flex;
  align-items: center;
  justify-content: center;
  background: radial-gradient(circle at 32% 28%, #6ee7b7 0%, #10b981 55%, #059669 100%);
  box-shadow: 0 8px 22px rgba(5, 150, 105, 0.34), inset 0 1.5px 2px rgba(255, 255, 255, 0.5);
  color: #ffffff;
  transition: top 0.22s cubic-bezier(0.22, 1, 0.36, 1), transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}
#situba-ptr-drop.is-visible:not(.is-refreshing) .ptr-orb {
  transition: none;
}
.ptr-ring {
  position: absolute;
  inset: -2px;
  border-radius: 999px;
  border: 2px solid rgba(16, 185, 129, 0.55);
  opacity: 0;
  pointer-events: none;
}
#situba-ptr-drop.is-ready .ptr-ring-1,
#situba-ptr-drop.is-refreshing .ptr-ring-1 {
  animation: ptrAirDropRing 1.35s cubic-bezier(0.16, 1, 0.3, 1) infinite;
}
#situba-ptr-drop.is-ready .ptr-ring-2,
#situba-ptr-drop.is-refreshing .ptr-ring-2 {
  animation: ptrAirDropRing 1.35s cubic-bezier(0.16, 1, 0.3, 1) 0.55s infinite;
}
@keyframes ptrAirDropRing {
  0% {
    transform: scale(0.95);
    opacity: 0.85;
  }
  100% {
    transform: scale(2.15);
    opacity: 0;
  }
}
.ptr-icon {
  position: relative;
  z-index: 2;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #ffffff;
}
.ptr-icon.ptr-spinning {
  animation: ptrSpin 0.85s linear infinite;
}
@keyframes ptrSpin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}
.ptr-caption {
  position: absolute;
  left: 50%;
  top: 62px;
  transform: translateX(-50%);
  white-space: nowrap;
  padding: 4px 11px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.92);
  border: 1px solid rgba(16, 185, 129, 0.26);
  box-shadow: 0 6px 16px rgba(6, 78, 59, 0.14);
  color: #065f46;
  font-size: 11px;
  font-weight: 700;
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
}

.swal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 9500;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: max(20px, env(safe-area-inset-top)) 16px max(20px, env(safe-area-inset-bottom));
  background: rgba(15, 23, 42, 0.44);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  animation: swalFadeIn 0.16s ease-out;
}
.swal-card {
  width: 100%;
  max-width: 400px;
  padding: 28px 24px 24px;
  text-align: center;
  background: rgba(255, 255, 255, 0.96);
  border: 1px solid rgba(255, 255, 255, 0.98);
  border-radius: 20px;
  box-shadow: 0 24px 60px rgba(6, 78, 59, 0.24);
  animation: swalPop 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}
@keyframes swalFadeIn {
  from { opacity: 0; }
  to { opacity: 1; }
}
@keyframes swalPop {
  from { opacity: 0; transform: scale(0.88) translateY(8px); }
  to { opacity: 1; transform: scale(1) translateY(0); }
}
.swal-icon-ring {
  width: 68px;
  height: 68px;
  margin: 0 auto 16px;
  border-radius: 999px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 3px solid transparent;
}
.swal-icon-ring.is-success {
  background: #ecfdf5;
  color: #059669;
  border-color: #a7f3d0;
}
.swal-icon-ring.is-error {
  background: #fef2f2;
  color: #dc2626;
  border-color: #fecaca;
}
.swal-icon-ring.is-warning {
  background: #fffbeb;
  color: #d97706;
  border-color: #fde68a;
}
.swal-icon-ring.is-info {
  background: #eff6ff;
  color: #0284c7;
  border-color: #bae6fd;
}
.swal-title {
  margin: 0 0 8px;
  font-size: 19px;
  font-weight: 800;
  color: var(--glass-heading);
}
.swal-text {
  margin: 0 0 22px;
  font-size: 13.5px;
  line-height: 1.55;
  color: #4b5563;
  word-break: break-word;
}
.swal-actions {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 10px;
}
.swal-actions .btn,
.swal-actions .glass-button-cta {
  min-width: 112px;
  justify-content: center;
}
.swal-primary-btn {
  min-width: 140px;
}
"#;
