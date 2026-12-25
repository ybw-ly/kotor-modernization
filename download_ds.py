# -*- coding: utf-8 -*-
"""DeadlyStream guest downloader (single or multi-file pages).
usage: download_ds.py OUT_DIR "PAGE_URL|OUTNAME[|MATCH_REGEX]" [...]
For multi-file pages, follows the confirmation page and selects the file whose name matches MATCH_REGEX (or contains OUTNAME stem)."""
import sys, re, os, time, urllib.parse, hashlib, html as htmlmod
import requests

UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36'


def fetch_to(session, url, referer, out_path, name_hint=None):
    with session.get(url, stream=True, timeout=90, headers={'Referer': referer}) as d:
        d.raise_for_status()
        cd = d.headers.get('Content-Disposition', '')
        mm = re.search(r'filename="?([^";]+)"?', cd)
        fn = htmlmod.unescape(mm.group(1)) if mm else None
        if name_hint:
            if os.path.splitext(name_hint)[1]:
                fn = name_hint
            elif fn:
                fn = name_hint + os.path.splitext(fn)[1]
        if not fn:
            fn = os.path.basename(urllib.parse.urlparse(url).path.rstrip('/')) + '.bin'
        fn = re.sub(r'[\\/:*?"<>|]+', '_', fn)
        dst = os.path.join(out_path, fn)
        tmp = dst + '.part'
        total = int(d.headers.get('Content-Length') or 0)
        got = 0; t0 = time.time(); mark = 0; h = hashlib.sha256(); last_print = t0
        with open(tmp, 'wb') as f:
            for chunk in d.iter_content(1024 * 256):
                if not chunk:
                    continue
                f.write(chunk); h.update(chunk); got += len(chunk)
                if time.time() - last_print > 5:
                    rate = (got - mark) / (time.time() - last_print) / 1048576
                    print('  %s: %.1f MB%s (%.1f MB/s)' % (fn, got / 1048576, (' / %.1f MB' % (total / 1048576)) if total else '', rate), flush=True)
                    mark = got; last_print = time.time()
        if total and got < total:
            raise RuntimeError('short read %d < %d' % (got, total))
        os.replace(tmp, dst)
        print('DONE %s bytes=%d sha256=%s' % (dst, os.path.getsize(dst), h.hexdigest()), flush=True)
        return dst


def download(page_url, out_dir, name=None, match=None):
    s = requests.Session()
    s.headers.update({'User-Agent': UA, 'Accept-Language': 'en-US,en;q=0.9'})
    os.makedirs(out_dir, exist_ok=True)
    r = s.get(page_url, timeout=40)
    r.raise_for_status()
    h = r.text
    m = re.search(r'href=["\']([^"\']*do=download[^"\']*)["\']', h)
    if not m:
        raise RuntimeError('no download link on ' + page_url)
    href = htmlmod.unescape(m.group(1)); href = urllib.parse.urljoin(page_url, href)
    rx = match or (re.escape(name) if name else None)
    # first hop may directly be the file or the "Download your files" page
    r2 = s.get(href, timeout=60, headers={'Referer': page_url})
    cd = r2.headers.get('Content-Disposition', '')
    if cd:
        # direct file: stream from this response? requests already loaded; save content
        mm = re.search(r'filename="?([^";]+)"?', cd); fn = mm.group(1) if mm else None
        if name:
            fn = name if os.path.splitext(name)[1] else (name + os.path.splitext(fn or '')[1])
        if not fn:
            fn = os.path.basename(urllib.parse.urlparse(href).path) + '.bin'
        fn = re.sub(r'[\\/:*?"<>|]+', '_', fn); dst = os.path.join(out_dir, fn); tmp = dst + '.part'
        with open(tmp, 'wb') as f: f.write(r2.content)
        os.replace(tmp, dst); print('DONE %s bytes=%d sha256=%s' % (dst, len(r2.content), hashlib.sha256(r2.content).hexdigest()), flush=True)
        return dst
    page = r2.text
    # parse confirmation page items: <span>filename</span> ... <a href='...'>Download</a>
    items = re.findall(r"([^<>]+\.(?:zip|7z|rar|exe|bin|msi|tar\.gz))</span>.*?<a href='([^']*do=download[^']*)'[^>]*data-action=\"download\"", page, re.S)
    if not items:
        # try single anchor with confirm=1
        m2 = re.search(r"href='([^']*confirm=1[^']*)'[^>]*data-action=\"download\"", page)
        if m2:
            return fetch_to(s, htmlmod.unescape(m2.group(1)), page_url, out_dir, name)
        with open(os.path.join(out_dir, (name or 'debug') + '.unexpected.html'), 'w', encoding='utf-8') as f: f.write(page)
        raise RuntimeError('no file items found on confirmation page; got %d bytes, title=%s' % (len(page), re.search(r'<title>(.*?)</title>', page, re.S).group(1) if '<title>' in page else '?'))
    chosen = None
    for fname, link in items:
        fname = htmlmod.unescape(fname).strip()
        if rx and re.search(rx, fname, re.I):
            chosen = (fname, htmlmod.unescape(link)); break
    if not chosen:
        if match:
            raise RuntimeError('no matching file among %r (match=%r)' % ([htmlmod.unescape(x[0]) for x in items], rx))
        chosen = (htmlmod.unescape(items[0][0]), htmlmod.unescape(items[0][1]))
    fname, link = chosen
    link = urllib.parse.urljoin(page_url, link)
    print('PICK %s' % fname, flush=True)
    return fetch_to(s, link, page_url, out_dir, name if name else None)


if __name__ == '__main__':
    out_dir = sys.argv[1]
    for arg in sys.argv[2:]:
        parts = arg.split('|')
        url = parts[0]; name = parts[1] if len(parts) > 1 and parts[1] else None; match = parts[2] if len(parts) > 2 and parts[2] else None
        try:
            download(url, out_dir, name, match)
        except Exception as e:
            print('FAIL', url, repr(e), flush=True)
