// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::sign_in_error_report
// Address: 0x100c6259c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app20sign_in_error_report(void *a0,struct_38 *a1,unsigned long *a2,unsigned long a3) // return-dupe x3
{
  bool v1; // w25 | zr
  char v2 [296]; // stack - 0x3a0
  long v3; // stack - 0xa8
  char v4 [16]; // d0 | q0 | stack - 0x100 | stack - 0x108 | stack - 0x88 | stack - 0x90 | w8
  unsigned long **v5; // stack - 0x240 | x8
  unsigned long *v6; // stack - 0x108 | x1 | x21 | x8
  long v7; // stack - 0x190 | x8
  char v8 [16]; // q0 | stack - 0x100 | stack - 0xc0
  char v9 [24]; // stack - 0x258
  char v10 [24]; // stack - 0x270
  char v11; // stack - 0x71
  bool v12; // w25 | zr
  long v13; // tmp_ldxn | x8
  long v14; // x0 | x22
  unsigned long v15; // x0
  struct_16 *v16; // x0 | x21
  unsigned long *v17; // x0 | x21
  unsigned long v18; // x1
  unsigned long v19; // x2
  long v20; // x8
  long *v21; // x8
  long v22; // x20
  unsigned long v23; // x26
  struct_38 v24; // q0 | stack - 0x3b0
  unsigned long v25; // d8
  unsigned long v26; // d0 | stack - 0x3b0
  long v27; // q0 | stack - 0x3a8
  char v28; // stack - 0x278
  void *v29; // stack - 0x238
  char *v30; // stack - 0x230 | x8
  void *v31; // stack - 0x228
  long v32; // stack - 0x188 | x8
  long v33; // stack - 0x180 | x20 | x22 | x8
  long v34; // stack - 0x100 | stack - 0xa8
  long v35; // stack - 0xa0 | stack - 0xf8 | x8
  unsigned long v36; // stack - 0x98 | stack - 0xb0 | stack - 0xf0 | x8
  unsigned long v37; // stack - 0xb0 | x8
  long v38; // stack - 0xa0
  unsigned long v39; // stack - 0x98 | x8
  long v40; // stack - 0x80 | stack - 0xf8 | x8 | x9
  
  v25 = a1->field_0x0;
  v22 = a1->field_0x8;
  if ((v22 != -1) && (v13 = *(long *)(v22 + 8), *(long *)(v22 + 8) = v13 + 1, v13 < 0)) {
    (*(void *)SoftwareBreakpoint(1,0x100c62b8c))(); // jump-as-call, return-dupe
    return;
  }
  v24 = a1[1];
  v23 = *a2;
  if (0x8000000000000006 <= v23) // branch-flip
    v12 = 0;
  else {
    v12 = v23 < 0x8000000000000000 && *(short *)&a2[6] == 0x192;
  }
  v14 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config7current();
  v13 = 0;
  if (0x8000000000000005 <= v23)
    v13 = v23 + 0x7ffffffffffffffb;
  if (3 <= v13) { // branch-flip
    if (v13 <= 4) {
      if (v13 != 3) { // branch-flip
        v15 = 0x1078096f9;
        v19 = 0x109551550;
        v18 = 0x3c;
      }
      else {
        v15 = 0x1078096c2;
        v19 = 0x109551538;
        v18 = 0x37;
      }
label_100c62734:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,v15,v18,v19);
      v28 = 0;
      goto label_100c6279c;
    }
    if (v13 != 5) { // branch-flip
      v19 = 0x109551580;
label_100c62790:
      v15 = 0x107809652;
      v18 = 0x24;
    }
    else {
      v15 = 0x107809735;
      v19 = 0x109551568;
      v18 = 0x12;
    }
label_100c62798:
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,v15,v18,v19);
label_100c6279c:
    v3 = 0;
    v38 = 1;
    v40 = 0x60000020;
    v39 = 0;
    *(unsigned long *)&v4[8] = 0x1095538a8;
    *(unsigned long *)v4 = (unsigned long *)&v3;
    if (__RNvXs1K_NtCsf6Ugp14WWaS_9delta_app13cloud_sessionNtB6_11SignInErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a2,v4)) {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,&v11,0x1095517e8,0x1095538d8);
      goto label_100c62b70;
    }
    v35 = v38;
    v34 = v3;
    v36 = v39;
    v6 = (unsigned long *)0x8000000000000003;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v5,v2,0x1078095f2,0xc,&v6);
    v1 = 0;
    if (!v14)
      v1 = v12;
label_100c62a70:
    if (!v1) goto label_100c62a74;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v6,0x107809747,0xd);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v16) {
      v16->field_0x0 = 1;
      v16->field_0x8 = 1;
      *(unsigned long **)v4 = v6;
      *(long *)&v4[8] = v34;
      v40 = v35;
      if (v33 == v7)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&v7);
      v21 = (long *)(v32 + v33 * 0x28);
      *v21 = (long)*(unsigned long *)v4;
      v21[1] = *(unsigned long *)&v4[8];
      v21[2] = v40;
      v21[3] = (long)v16;
      v21[4] = 0x109505f78;
      v33 += 1;
      memcpy(a0,&v5,0x130);
      if (v22 == -1)
        return;
      v13 = *(long *)(v22 + 8);
      *(long *)(v22 + 8) = v13 + -1;
      LORelease();
      if (v13 != 1)
        return;
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      return;
    }
  }
  else {
    if (v13) {
      if (v13 != 1) { // branch-flip
        v15 = 0x107809697;
        v19 = 0x109551520;
        v18 = 0x2b;
      }
      else {
        v15 = 0x107809676;
        v19 = 0x109551508;
        v18 = 0x21;
      }
      goto label_100c62798;
    }
    v20 = v23 ^ 0x8000000000000000;
    if (0 <= (long)v23)
      v20 = 3;
    if (v20 <= 2) {
      if (!v20) {
        v15 = 0x107809588;
        v19 = 0x109551448;
        v18 = 0x3d;
        goto label_100c62798;
      }
      if (v20 == 1) goto label_100c62780;
      if (a3 & 1) {
        v15 = 0x1078095c5;
        v19 = 0x109551478;
        v18 = 0xf;
        goto label_100c62734;
      }
      v6 = &a2[1];
      v5 = &v6;
      v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v10,0x109362a8e,&v5);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v2,v10,0x109551460);
      goto label_100c6279c;
    }
    if (v20 != 3) {
      if (v20 != 4) {
label_100c62780:
        v19 = 0x1095514f0;
        goto label_100c62790;
      }
      v15 = 0x10780962a;
      v19 = 0x1095514d8;
      v18 = 0x28;
      goto label_100c62798;
    }
    if (*(short *)&a2[6] != 0x192) {
      *(unsigned short *)v4 = *(short *)&a2[6];
      v5 = &v6;
      v29 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      v30 = v4;
      v31 = __RNvXs3_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3imptNtB9_7Display3fmt;
      v6 = a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x109362aa8,&v5);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v2,v9,0x109551490);
      goto label_100c6279c;
    }
    if (!v14) {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,0x1078095d4,0x1e,0x1095514a8);
      __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtNtCsf6Ugp14WWaS_9delta_app13cloud_session11SignInErrorNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(v8,a2);
      v35 = SUB168(*(unsigned __int128 *)v8,8);
      v34 = SUB168(*(unsigned __int128 *)v8,0);
      v36 = v37;
      v6 = (unsigned long *)0x8000000000000003;
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v5,v2,0x1078095f2,0xc,&v6);
      v1 = v12;
      goto label_100c62a70;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8hsSsqM5tuH_9delta_app(v2,0x1078095fe,0x2c,0x1095514c0);
    __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtNtCsf6Ugp14WWaS_9delta_app13cloud_session11SignInErrorNtB5_12SpecToString14spec_to_stringCs8hsSsqM5tuH_9delta_app(v8,a2);
    v35 = SUB168(*(unsigned __int128 *)v8,8);
    v34 = SUB168(*(unsigned __int128 *)v8,0);
    v36 = v37;
    v6 = (unsigned long *)0x8000000000000003;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&v5,v2,0x1078095f2,0xc,&v6);
label_100c62a74:
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v6,0x1078078af,5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
    if (v17) {
      *v17 = 1;
      v17[1] = 1;
      v17[2] = v25;
      v17[3] = v22;
      v26 = v24.field_0x0;
      v27 = v24.field_0x8;
      v17[4] = v26;
      v17[5] = v27;
      *(unsigned long **)v4 = v6;
      *(long *)&v4[8] = v34;
      v40 = v35;
      if (v33 == v7)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&v7);
      v21 = (long *)(v32 + v33 * 0x28);
      *v21 = (long)*(unsigned long *)v4;
      v21[1] = *(unsigned long *)&v4[8];
      v21[2] = v40;
      v21[3] = (long)v17;
      v21[4] = 0x109505fa8;
      v33 += 1;
      memcpy(a0,&v5,0x130);
      return;
    }
label_100c62b70:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(void *)SoftwareBreakpoint(1,0x100c62b8c))();
  return;
}
