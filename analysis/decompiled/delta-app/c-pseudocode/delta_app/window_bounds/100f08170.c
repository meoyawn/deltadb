// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::window_bounds::WindowBoundsPersistence>::from_preloaded
// Address: 0x100f08170; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs8hsSsqM5tuH_9delta_app13window_boundsNtB4_23WindowBoundsPersistence14from_preloaded(unsigned long *a0,void *a1,unsigned long a2,unsigned long a3,unsigned long a4,struct_159 *a5,unsigned long a6)
{
  long *v1; // stack - 0x90 | x25
  long v2; // x28 | x9
  long v3; // x8
  unsigned char v4; // stack - 0x80 | w8
  char v5; // stack - 0x78
  long *v6; // stack - 0x90 | x25
  long *v7; // stack - 0xe8 | x0 | x20 | x24 | x27
  unsigned long *v8; // x0
  unsigned long v9; // stack - 0xf0 | x1 | x27 | x8
  unsigned long v10; // x2
  bool v11; // w19
  unsigned long v12; // x22 | x23 | x27 | x9
  unsigned long v13; // x19 | x23
  long v14; // x24 | x9
  long *v15; // stack - 0xe8 | x0 | x20 | x24 | x26 | x27
  void *v16; // stack - 0x118 | x27
  char v17 [16]; // b0 | d0 | h0 | q0 | s0 | stack - 0xd0
  void *v18; // d1 | stack - 0xe0
  unsigned long v19; // q1 | stack - 0xd8
  long v20; // d0 | stack - 0xc0
  long v21; // q0 | stack - 0xb8
  long v22; // d1 | stack - 0xb0
  long v23; // q1 | stack - 0xa8
  long v24; // d0 | stack - 0xa0
  long v25; // q0 | stack - 0x98
  long v26; // stack - 0x88 | x8
  undefined7 v27; // stack - 0x7f
  undefined7 v28; // stack - 0x77
  char v29; // stack - 0x70
  undefined7 v30; // stack - 0x6f
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8displays(&v4,a6);
  v7 = (long *)CONCAT71(v28,v5);
  v12 = CONCAT71(v30,v29);
  v9 = CONCAT71(v27,v4);
  v14 = a5->field_0x0;
  if (v14 != -1) { // branch-flip
    if (a5->field_0x10 == a2) {
      v16 = a5->field_0x8;
      if (!memcmp(v16,a1,a2)) {
        v13 = v12 << 4;
        v12 = a5->field_0x30;
        v2 = a5->field_0x38;
        v15 = v7;
        do {
          if (!v13) {
            v12 = *(long *)a5->field_0x18;
            v15 = a5->field_0x20;
            if (v14)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v14,1);
            if (0xfffffffffffffffe <= (unsigned long)(v12 - 1U)) // branch-flip
              v14 = -1;
            else {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v12,1);
              v14 = -1;
            }
            goto label_100f08428;
          }
          v1 = (long *)*v15;
          v26 = v15[1];
          v6 = v1;
          (**(void **)(v26 + 0x28))(&v4,(long)v1 + (*(long *)(v26 + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10);
          if (v4 & 1) { // branch-flip
            __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v5);
            v11 = 1;
            v3 = *v1 + -1;
            *v1 = v3;
          }
          else {
            v11 = CONCAT17(v5,v27) != v12 || CONCAT17(v29,v28) != v2;
            v3 = *v1 + -1;
            *v1 = v3;
          }
          if (!v3)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&v6);
          v15 = &v15[2];
          v13 -= 0x10;
        } while (v11);
        v20 = a5->field_0x28;
        v21 = a5->field_0x30;
        v22 = a5->field_0x38;
        v23 = a5->field_0x40;
        v24 = a5->field_0x48;
        v25 = a5->field_0x50;
        v18 = a5->field_0x8;
        v19 = a5->field_0x10;
        v17[0] = a5->field_0x18[0];
        v17[1] = a5->field_0x18[1];
        v17[2] = a5->field_0x18[2];
        v17[3] = a5->field_0x18[3];
        v17[4] = a5->field_0x18[4];
        v17[5] = a5->field_0x18[5];
        v17[6] = a5->field_0x18[6];
        v17[7] = a5->field_0x18[7];
        *(unsigned long *)&v17[8] = (unsigned long)a5->field_0x20;
        if (v13) {
          v13 >>= 4;
          do {
            v12 = *(long *)*v15 + -1;
            *(long *)*v15 = v12;
            if (!v12)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
            v15 = &v15[2];
            v13 -= 1;
          } while (v13);
        }
label_100f08428:
        if (v9)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9 << 4,8);
        goto label_100f082c8;
      }
    }
    if (v12) {
      v15 = v7;
      do {
        v2 = *(long *)*v15 + -1;
        *(long *)*v15 = v2;
        if (!v2)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
        v15 = &v15[2];
        v12 -= 1;
      } while (v12);
    }
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9 << 4,8);
    if (v14)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5->field_0x8,v14,1);
    v9 = *(long *)a5->field_0x18;
    if ((v9 != -1) && (v9)) {
      v7 = a5->field_0x20;
      v10 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,v10); // crossjump-dupe
    }
  }
  else {
    if (v12) {
      v15 = v7;
      do {
        v14 = *(long *)*v15 + -1;
        *(long *)*v15 = v14;
        if (!v14)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
        v15 = &v15[2];
        v12 -= 1;
      } while (v12);
    }
    if (v9) {
      v9 <<= 4;
      v10 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,v10);
    }
  }
  v14 = -1;
label_100f082c8:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
  if (v8) {
    *v8 = 1;
    v8[1] = 1;
    v8[2] = 0;
    v8[3] = v14;
    v8[8] = v20;
    v8[9] = v21;
    v8[10] = v22;
    v8[0xb] = v23;
    v8[0xc] = v24;
    v8[0xd] = v25;
    v8[4] = (unsigned long)v18;
    v8[5] = v19;
    v8[6] = *(unsigned long *)v17;
    v8[7] = *(unsigned long *)&v17[8];
    *a0 = (unsigned long)a1;
    a0[1] = a2;
    a0[2] = (unsigned long)v8;
    a0[3] = a3;
    a0[4] = a4;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
