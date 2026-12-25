# -*- coding: utf-8 -*-
"""Download & install additional DeadlyStream loose-file HD texture/UI/FX mods (flat into Override, asset files only)."""
import sys, os, re, json, time, shutil, subprocess, hashlib
from pathlib import Path
sys.path.insert(0, r'<WORKSPACE>\agentworkplace3\kotor-modernize')
import download_ds as D

W = Path(r'<WORKSPACE>\agentworkplace3\kotor-modernize')
DL = W / 'downloads_hd'; ST = W / 'staging_hd'
DL.mkdir(exist_ok=True); ST.mkdir(exist_ok=True)
SEVEN = r'C:\Program Files\7-Zip\7z.exe'
ALLOWED = {'tga', 'tpc', 'txi', 'dds', 'gui', 'mdl', 'mdx'}

BATCH = [
    ('k1', 723, 'HQ Skyboxes II'), ('k1', 938, 'HQ Cockpit Skyboxes'), ('k1', 260, 'Hires Beam Effects'),
    ('k1', 455, 'HD Fire & Ice'), ('k1', 1125, 'Background Improvements'), ('k1', 1262, 'Star Map Revamp'),
    ('k1', 1815, 'Pretty Good Icons'), ('k1', 1909, 'HD UI Elements'), ('k1', 1213, 'HD NPC Portraits'),
    ('k1', 1547, 'HD PC Portraits'), ('k1', 2442, 'HD Sign Placeable'), ('k1', 2277, 'HD Kiosk'),
    ('k1', 2441, 'HD Desk'), ('k1', 2434, 'HD Weapon Placeables'), ('k1', 2222, 'HD Workbench'),
    ('k1', 1925, 'Terminal Texture'), ('k1', 1361, 'HD Pazaak Cards'), ('k1', 2430, 'HD Stun Batons'),
    ('k1', 2409, 'HD Grenades & Mines'),
    ('k2', 2286, 'Ritual and Water Textures'), ('k2', 949, 'Backdrop Improvements'), ('k2', 1217, 'Citadel Station Backdrop'),
    ('k2', 931, 'HD Cockpit Skyboxes'), ('k2', 221, 'Hires Beam Effects'), ('k2', 454, 'Fire and Ice HD'),
    ('k2', 1272, 'Blaster Visual Effects'), ('k2', 1536, 'Upscaled Icon Overhaul'), ('k2', 1255, 'Replacement Loadscreens'),
    ('k2', 1770, 'HD NPC Portraits'), ('k2', 1769, 'HD PC Portraits'), ('k2', 2442, 'HD Sign Placeable'),
    ('k2', 2277, 'HD Kiosk'), ('k2', 2441, 'HD Desk'), ('k2', 2222, 'HD Workbench'), ('k2', 1925, 'HD Terminal Texture'),
    ('k2', 2063, 'Neglected Computer Panel'), ('k2', 2588, 'Random Panels'), ('k2', 2314, 'Spark Effect'),
    ('k2', 283, 'New Holocron Textures'),
]
# pages: DeadlyStream file URL is /files/file/<id>-slug/ ; redirects work with just /files/file/<id>/ ? use full from mods json
mods = {}
for tag in ('k1', 'k2'):
    for x in json.loads((W / 'research' / ('%s_mods.json' % tag)).read_text(encoding='utf-8')):
        m = re.search(r'deadlystream\.com/files/file/(\d+)', x.get('url') or '')
        if m and x.get('name'):
            mods.setdefault((tag, int(m.group(1))), x)
log = []
for tag, fid, label in BATCH:
    x = mods.get((tag, fid))
    if not x:
        log.append({'tag': tag, 'id': fid, 'label': label, 'status': 'no-url'}); continue
    url = x['url']
    sub = DL / ('%s_%d' % (tag, fid)); sub.mkdir(exist_ok=True)
    try:
        # reuse already downloaded file if any
        existing = [p for p in sub.iterdir() if p.is_file() and p.suffix.lower() not in ('.part',)]
        if existing:
            path = existing[0]
        else:
            # download into sub; capture chosen filename from function return
            path = Path(D.download(url, str(sub), name=str(fid), match=None))
        # extract into staging/id
        ext = ST / ('%s_%d' % (tag, fid))
        if not ext.exists():
            ext.mkdir(parents=True)
            r = subprocess.run([SEVEN, 'x', '-y', '-o' + str(ext), str(path)], capture_output=True, text=True, errors='replace')
            if r.returncode != 0:
                raise RuntimeError('7z failed: ' + (r.stderr or '')[-150:])
        game = (Path(r'J:\SteamLibrary\steamapps\common\swkotor') if tag == 'k1'
                else Path(r'J:\SteamLibrary\steamapps\common\Knights of the Old Republic II'))
        ov = game / 'Override'
        n = 0; skipped = 0
        for f in ext.rglob('*'):
            if f.is_file() and f.suffix.lower().lstrip('.') in ALLOWED:
                shutil.copyfile(f, ov / f.name); n += 1
        # duplicate tga/tpc cleanup: delete tpc when both exist
        tga = {p.stem.lower() for p in ov.glob('*.tga')}
        removed = []
        for p in list(ov.glob('*.tpc')):
            if p.stem.lower() in tga:
                p.unlink(); removed.append(p.name)
        log.append({'tag': tag, 'id': fid, 'label': label, 'file': path.name, 'bytes': path.stat().st_size,
                    'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'copied': n, 'dup_tpc_removed': len(removed), 'status': 'ok'})
        print('OK', tag, fid, label, 'copied', n, 'removed_dup', len(removed), flush=True)
    except Exception as e:
        log.append({'tag': tag, 'id': fid, 'label': label, 'status': 'FAIL', 'error': repr(e)[:200]})
        print('FAIL', tag, fid, label, repr(e)[:160], flush=True)
    (W / 'logs' / 'hd_batch.json').write_text(json.dumps(log, ensure_ascii=False, indent=2), encoding='utf-8')
print('DONE total', len(log), 'ok', sum(1 for x in log if x.get('status') == 'ok'), 'fail', sum(1 for x in log if x.get('status') == 'FAIL'))
