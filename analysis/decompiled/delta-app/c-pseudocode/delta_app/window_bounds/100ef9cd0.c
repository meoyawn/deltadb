// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::window_bounds::PersistedWindowBounds>::connected_display_id
// Address: 0x100ef9cd0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMs0_NtCs8hsSsqM5tuH_9delta_app13window_boundsNtB5_21PersistedWindowBounds20connected_display_id(void *a0,unsigned long a1)
{
  long *v1; // stack - 0x78 | stack - 0x88 | x26
  long v2; // x22
  long v3; // x8 | x9
  long *v4; // x19 | x20 | x27 | x8
  unsigned long v5; // stack - 0x90 | x23
  long *v6; // x19 | x20
  char v7; // stack - 0x78 | w8
  char v8; // stack - 0x70
  long *v9; // stack - 0x78 | stack - 0x88 | x26
  char *v10; // x0 | x1 | x21
  char v11 [16]; // x1:x0 | x22
  unsigned long v12; // x24 | x8
  long v13; // stack - 0x70 | stack - 0x80 | x28 | x8
  long v14; // x25 | x8
  long *v15; // x19 | x20 | x27 | x8
  unsigned long v16; // x0 | x22
  long v17; // stack - 0x70 | stack - 0x80 | x28
  undefined7 v18; // stack - 0x77
  undefined7 v19; // stack - 0x6f
  char v20; // stack - 0x68
  undefined7 v21; // stack - 0x67
  
  v10 = &v7;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8displays(&v7,a1);
  v6 = (long *)CONCAT71(v19,v8);
  v3 = CONCAT71(v21,v20);
  v5 = CONCAT71(v18,v7);
  if (v3) { // branch-flip
    v14 = ((long *)a0)[6];
    v2 = ((long *)a0)[7];
    v4 = v6;
    do {
      v15 = &v4[2];
      v1 = (long *)*v4;
      v13 = v4[1];
      v12 = *(long *)(v13 + 0x10) - 1U & 0xfffffffffffffff0;
      v9 = v1;
      v17 = v13;
      (**(void **)(v13 + 0x28))(&v7,(long)v1 + v12 + 0x10);
      if (v7 != '\x01') { // branch-flip
        if (CONCAT17(v20,v19) == v2 && CONCAT17(v8,v18) == v14) {
          v18 = (undefined7)((unsigned long)v1 >> 8);
          v7 = (char)v1;
          v19 = (undefined7)((unsigned long)v13 >> 8);
          v8 = (char)v13;
          v10 = (char *)(**(void **)(v13 + 0x20))((long)v1 + v12 + 0x10);
          v14 = *v1;
          *v1 = v14 + -1;
          if (!(v14 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&v7);
          v16 = 1;
          goto label_100ef9dc0;
        }
      }
      else {
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v8);
      }
      v13 = *v1;
      *v1 = v13 + -1;
      if (!(v13 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&v9);
      v4 = v15;
    } while (v15 != &v6[v3 * 2]);
    v16 = 0;
  }
  else {
    v16 = 0;
    v15 = v6;
label_100ef9dc0:
    v12 = (long)&v6[v3 * 2] - (long)v15;
    if (v12) {
      v12 >>= 4;
      do {
        v3 = *(long *)*v15 + -1;
        *(long *)*v15 = v3;
        if (!v3)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
        v15 = &v15[2];
        v12 -= 1;
      } while (v12);
    }
  }
  if (v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5 << 4,8);
  *(unsigned long *)&v11[8] = (unsigned long)v10;
  *(unsigned long *)v11 = v16;
  return *(unsigned __int128 *)v11;
}
