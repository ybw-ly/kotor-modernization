# -*- coding: utf-8 -*-
"""Apply KOTOR 1 UnWIS-style resolution patches to an editable swkotor.exe (1.03), based on
Inas1234/kotor_one_click_patch (MIT) / UnWIS workflow. Usage: apply_k1_widescreen.py <swkotor.exe> WIDTH HEIGHT [--dry]"""
import sys, struct, hashlib, json, os, time

BINARY_PATCHES = [
    # name, sig hex, wild mask ('1'=wildcard), x_off, y_off, z_off, occur, set_x, set_y, set_z
    ('Base resolution patch', '3D20030000EFEFEFEFEFEF58020000', '000001111110000', 1, 11, None, 1, None, None, None),
    ('Interface layout 1024', '3D00040000B329EFEFEFEFEFEFEFEFEF3D00050000EFEF3D40060000', '0000000111111111000001100000', 1, 17, 24, 1, 1024, 0, 0),
    ('Movies edit 1', '800200007515813DD8D17800E001', '00000000000000', 0, 12, None, 1, None, None, None),
    ('Movies edit 2', '80020000C7442410E001', '0000000000', 0, 8, None, 1, None, None, None),
]


def find_sig(data, sig_hex, wild_mask, occur):
    sig = bytes.fromhex(sig_hex)
    wild = [c == '1' for c in wild_mask]
    assert len(sig) == len(wild), (len(sig), len(wild))
    count = 0
    for i in range(0, len(data) - len(sig) + 1):
        ok = True
        for j in range(len(sig)):
            if not wild[j] and data[i + j] != sig[j]:
                ok = False
                break
        if ok:
            count += 1
            if count == occur:
                return i
    return None


def patch(data, width, height, dry=False):
    rep = []
    for name, sig, wild, xo, yo, zo, occur, sx, sy, sz in BINARY_PATCHES:
        pos = find_sig(data, sig, wild, occur)
        if pos is None:
            raise RuntimeError('signature not found: ' + name)
        vals = [('x', xo, sx if sx is not None else width), ('y', yo, sy if sy is not None else height),
                ('z', zo, sz if sz is not None else height)]
        item = {'name': name, 'found_at': '0x%X' % pos, 'writes': []}
        for label, off, val in vals:
            if off is not None:
                at = pos + off
                old = struct.unpack_from('<I', data, at)[0]
                item['writes'].append({'offset': '0x%X' % at, 'old': old, 'new': val})
                if not dry:
                    struct.pack_into('<I', data, at, val)
        rep.append(item)
    return rep


if __name__ == '__main__':
    exe = sys.argv[1]; width = int(sys.argv[2]); height = int(sys.argv[3]); dry = '--dry' in sys.argv
    data = bytearray(open(exe, 'rb').read())
    before_sha = hashlib.sha256(data).hexdigest()
    rep = patch(data, width, height, dry)
    out = {'exe': exe, 'width': width, 'height': height, 'before_sha256': before_sha, 'dry': dry, 'patches': rep}
    if not dry:
        # backup once
        if not os.path.exists(exe + '.widescreen.bak'):
            open(exe + '.widescreen.bak', 'wb').write(bytes(data[:0]) or open(exe, 'rb').read())
        open(exe, 'wb').write(bytes(data))
        out['after_sha256'] = hashlib.sha256(data).hexdigest()
    print(json.dumps(out, ensure_ascii=False, indent=2))
