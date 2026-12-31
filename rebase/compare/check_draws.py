"""Test of draws.py without the game and without apitrace: a made-up list of calls."""
import draws

D = "IDirect3DDevice9::"; LINES = f"""10 {D}SetRenderTarget(this = 0x1, RenderTargetIndex = 0, pRenderTarget = 0xaa) = D3D_OK
11 {D}SetVertexShader(this = 0x1, pShader = 0x51) = D3D_OK
12 {D}SetPixelShader(this = 0x1, pShader = 0x52) = D3D_OK
13 {D}SetTexture(this = 0x1, Stage = 0, pTexture = 0x71) = D3D_OK
14 {D}DrawIndexedPrimitive(this = 0x1, PrimitiveType = D3DPT_TRIANGLELIST, BaseVertexIndex = 0, MinVertexIndex = 0, NumVertices = 4, startIndex = 0, primCount = 100) = D3D_OK
15 {D}SetRenderTarget(this = 0x1, RenderTargetIndex = 1, pRenderTarget = 0xcc) = D3D_OK
16 {D}DrawPrimitive(this = 0x1, PrimitiveType = D3DPT_TRIANGLESTRIP, StartVertex = 0, PrimitiveCount = 2) = D3D_OK
17 {D}SetTexture(this = 0x1, Stage = 0, pTexture = NULL) = D3D_OK
18 {D}SetRenderTarget(this = 0x1, RenderTargetIndex = 0, pRenderTarget = 0xbb) = D3D_OK
19 {D}SetPixelShader(this = 0x1, pShader = 0x53) = D3D_OK
20 IDirect3DTexture9::Release(this = 0x71) = 0
21 {D}DrawPrimitive(this = 0x1, PrimitiveType = D3DPT_TRIANGLELIST, StartVertex = 0, PrimitiveCount = 7) = D3D_OK
22 {D}Present(this = 0x1, pSourceRect = NULL) = D3D_OK""".splitlines()

out = draws.listed(LINES); print(*out, sep="\n"); assert len(out) == 2, "a second target beside the first is no new stretch"
for line, want in zip(out, (("14 ", "target 0xaa: 2 draws, 102 triangles, 1 pairs", "0x51/0x52"), ("21 ", "target 0xbb: 1 draws, 7 triangles, 1 pairs", "0x51/0x53", "end -"))):
    for w in want: assert w in line, f"{w!r} is not in {line!r}"
s = "IDirect3DSurface9::"; got = list(draws.unlocked([f"1 {s}LockRect(this = 0xa, pLockedRect = 0x1) = D3D_OK", "2 memcpy(dest = 0x5, n = 9)", f"3 {s}UnlockRect(this = 0xa) = D3D_OK", "4 memcpy(dest = 0x5, n = 9)", f"5 {s}UnlockRect(this = 0xa) = D3D_OK",
    "6 memcpy(dest = 0x5, n = 9)", "7 IDirect3DVertexBuffer9::Unlock(this = 0xa) = D3D_OK", f"8 {s}UnlockRect(this = 0xa) = D3D_OK",
    f"9 {s}LockRect(this = 0xa, pLockedRect = 0x1) = D3D_OK", "10 IDirect3DTexture9::GetSurfaceLevel(this = 0xb, Level = 0, ppSurfaceLevel = &0xa) = D3D_OK", "11 memcpy(dest = 0x5, n = 9)", f"12 {s}UnlockRect(this = 0xa) = D3D_OK"])); assert got == ["4", "11"], f"only the write into what is not locked is left out: {got}"
for a in (["show", "nobody"], ["picture", "nobody"], ["after", "nobody", "5"], ["calls", "nobody", "1", "2"]):
    try: draws.main(a); assert False, "a missing recording must be reported"
    except ValueError as e: assert "no recording nobody" in str(e), e
print("OK")
