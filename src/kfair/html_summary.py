"""Zero-JS CSP-hardened Executive Financial AI Risk Matrix HTML generator for K-FAIR."""

from __future__ import annotations

from collections.abc import Iterable, Mapping
from html import escape
from pathlib import Path


def render_risk_matrix_html(
    services: Iterable[Mapping[str, object]],
    title: str = "K-FAIR 금융 AI 리스크 거버넌스 요약 보고서",
) -> str:
    items = list(services)
    rows = "".join(
        f"<tr><td><b>{escape(str(s.get('name', '')))}</b></td>"
        f"<td class='mono'>{float(s.get('score', 0) or 0):.1f} / 100</td>"
        f"<td><span class='tag t-{escape(str(s.get('tier', 'low')).lower())}'>"
        f"{escape(str(s.get('tier', 'LOW')).upper())}</span></td>"
        f"<td>{escape(str(s.get('controls', '-')))}</td></tr>"
        for s in items
    )
    return (
        "<!doctype html><html lang='ko'><head><meta charset='utf-8'>"
        "<meta name='viewport' content='width=device-width,initial-scale=1'>"
        "<meta http-equiv='Content-Security-Policy' content=\"default-src 'none'; style-src 'unsafe-inline'\">"
        f"<title>{escape(title)}</title><style>"
        ":root{--bg:#f4f7fb;--sf:#fff;--ink:#111827;--mute:#5b6b88;--line:#d8e1ef;--low:#16a34a;--med:#d97706;--high:#ea580c;--crit:#dc2626}"
        "@media(prefers-color-scheme:dark){:root{--bg:#0b1020;--sf:#121a2e;--ink:#e8eefc;--mute:#94a3c4;--line:#253456;--low:#22c55e;--med:#fbbf24;--high:#fb923c;--crit:#f87171}}"
        "*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:14px/1.55 system-ui,'Noto Sans KR',sans-serif}"
        "main{max-width:1020px;margin:0 auto;padding:28px 20px 64px}.card{background:var(--sf);border:1px solid var(--line);border-radius:14px;padding:20px 24px}"
        "h1{margin:0 0 14px;font-size:21px}table{width:100%;border-collapse:collapse}th,td{padding:10px;border-bottom:1px solid var(--line);text-align:left}"
        "th{color:var(--mute);font-size:12px}.mono{font-family:ui-monospace,Consolas,monospace}"
        ".tag{padding:2px 9px;border-radius:999px;font-size:11.5px;font-weight:700}"
        ".t-low{background:rgba(22,163,74,.14);color:var(--low)}.t-medium{background:rgba(217,119,6,.15);color:var(--med)}"
        ".t-high{background:rgba(234,88,12,.15);color:var(--high)}.t-critical{background:rgba(220,38,38,.16);color:var(--crit)}"
        "</style></head><body><main><section class='card'>"
        f"<h1>{escape(title)}</h1>"
        "<table><thead><tr><th>금융 AI 서비스</th><th>리스크 점수</th><th>거버넌스 등급</th><th>핵심 통제 항목</th></tr></thead>"
        f"<tbody>{rows}</tbody></table></section></main></body></html>"
    )


def write_risk_matrix_html(services: Iterable[Mapping[str, object]], output: str | Path) -> Path:
    p = Path(output)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(render_risk_matrix_html(services), encoding="utf-8")
    return p
