'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';

const NAV = [
  { href: '/dashboard', label: 'Dashboard', icon: '⬡' },
  { href: '/upload',    label: 'Upload',     icon: '⬆' },
  { href: '/history',   label: 'History',    icon: '◷' },
  { href: '/settings',  label: 'Settings',   icon: '⚙' },
];

export function Sidebar() {
  const path = usePathname();

  return (
    <nav className="sidebar">
      <div className="sidebar-logo">
        <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
          <div style={{
            width: 36, height: 36, borderRadius: 8,
            background: 'linear-gradient(135deg, #4f9eff, #a78bfa)',
            display: 'flex', alignItems: 'center', justifyContent: 'center',
            fontSize: 18, fontWeight: 800,
          }}>⬡</div>
          <div>
            <div style={{ fontSize: 15, fontWeight: 700, color: 'var(--text-primary)' }}>GeoVerse</div>
            <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>Multi-Cloud Upload</div>
          </div>
        </div>
      </div>

      <div className="sidebar-nav">
        {NAV.map(item => (
          <Link
            key={item.href}
            href={item.href}
            className={`nav-item ${path.startsWith(item.href) ? 'active' : ''}`}
            id={`nav-${item.label.toLowerCase()}`}
          >
            <span style={{ fontSize: 16 }}>{item.icon}</span>
            {item.label}
          </Link>
        ))}
      </div>

      <div style={{ padding: '16px 20px', borderTop: '1px solid var(--border)' }}>
        <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>Connected to</div>
        <div style={{
          display: 'flex', alignItems: 'center', gap: 6, marginTop: 4,
          fontSize: 13, color: 'var(--accent-green)',
        }}>
          <span style={{ width: 6, height: 6, borderRadius: '50%', background: 'var(--accent-green)', display: 'inline-block' }} />
          APISIX Gateway
        </div>
      </div>
    </nav>
  );
}
