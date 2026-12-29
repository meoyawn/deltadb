// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::language_model
// Address: 0x103e97ae4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdzX1M7stki_21language_models_cloud14language_model(struct_81 *a0,void *a1) // return-dupe
{
  unsigned char v1; // w27
  unsigned char v2; // w26 | w9
  char v3; // stack - 0x274 | w14 | w8
  char v4; // stack - 0x28c | w9
  char v5; // stack - 0x290 | w11 | w8
  char v6; // stack - 0x298 | w14 | w9
  char v7; // stack - 0x29c | w15 | w8
  char v8; // stack - 0x2a0 | w14 | w8
  char v9; // w28
  unsigned char v10; // w11
  char v11; // stack - 0x210 | stack - 0x278 | w13 | w8
  unsigned long v12; // d0 | d2 | stack - 0x178 | stack - 0x90 | x1
  char v13; // stack - 0x210 | stack - 0x278 | w8
  unsigned long v14; // d2 | stack - 0x1d8 | stack - 0xd8
  char v15 [16]; // d2 | q0 | q2 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x88 | stack - 0x90 | stack - 0xc0
  long v16; // stack - 0xa8 | x1
  void *v17; // stack - 0x118 | x8
  char v18 [17]; // stack - 0x71
  bool v19; // stack - 0x2b4 | tmpzr | w8 | w9 | zr
  bool v20; // stack - 0x294 | tmpzr | w13 | w8 | zr
  int v21; // w8
  int v22; // w8
  char (*v23)[16]; // x8
  unsigned long v24; // stack - 0x240 | x13 | x8
  unsigned long v25; // x8
  unsigned long v26; // stack - 0xf0 | stack - 0xf8 | x21 | x23
  long v27; // ram 0x1099fcbc0 | tmp_ldxn | x24 | x8 | x9
  unsigned long v28; // x25 | x9
  char v29 [16]; // q0 | stack - 0x250
  unsigned __int128 v30; // x1:x0
  char *v31; // stack - 0x288 | x14 | x8
  unsigned long v32; // d0 | ram 0x109781308 | ram 0x109781320 | ram 0x109781338 | ram 0x109781350 | stack - 0x270
  unsigned long v33; // q0 | ram 0x109781310 | ram 0x109781328 | ram 0x109781340 | ram 0x109781358 | stack - 0x268
  unsigned long v34; // ram 0x109781318 | ram 0x109781330 | ram 0x109781348 | ram 0x109781360 | stack - 0x260 | x13 | x8
  unsigned long v35; // d0 | stack - 0x250
  unsigned long v36; // q0 | stack - 0x248
  unsigned long v37; // d0 | stack - 0x230
  undefined7 v38; // stack - 0x228
  char v39; // stack - 0x200 | stack - 0x221
  undefined7 v40; // stack - 0x1ff | stack - 0x220
  undefined7 v41; // stack - 0x20f
  void *v42; // stack - 0x208
  char v43; // stack - 0x200
  undefined7 v44; // stack - 0x1ff
  unsigned long v45; // stack - 0x1f0
  unsigned long v46; // q0 | stack - 0x1e8
  unsigned long v47; // stack - 0x1e0 | x17
  unsigned long v48; // d2 | stack - 0x1c0 | stack - 0xc0
  unsigned long v49; // q2 | stack - 0x1b8 | stack - 0xb8
  unsigned long v50; // stack - 0x1b0 | stack - 0xb0 | x15 | x16
  unsigned long v51; // d0 | ram 0x1097813c8 | stack - 0x1a8
  unsigned long v52; // q0 | ram 0x1097813d0 | stack - 0x1a0
  unsigned long v53; // ram 0x1097813d8 | stack - 0x198 | x14
  char v54 [16]; // q1 | ram 0x1097813e0 | stack - 0x190
  unsigned long v55; // ram 0x1097813f0 | stack - 0x180 | x15
  unsigned long v56; // d0 | d2 | stack - 0x178 | stack - 0x90
  unsigned long v57; // q0 | q2 | stack - 0x170 | stack - 0x88
  unsigned long v58; // stack - 0x168 | stack - 0x80 | x0
  char v59; // stack - 0x160
  char v60; // stack - 0x148
  char v61; // stack - 0x130
  unsigned long v62; // stack - 0x110
  unsigned long v63; // stack - 0x108
  unsigned long v64; // stack - 0xf0 | stack - 0xf8 | x21
  unsigned long v65; // stack - 0xf0 | stack - 0xf8 | x21
  unsigned int v66; // stack - 0xe8
  char v67; // stack - 0xe4
  unsigned long v68; // stack - 0xe3
  unsigned short v69; // stack - 0xdb
  unsigned long v70; // q2 | stack - 0x1d0 | stack - 0xd0
  unsigned long v71; // stack - 0x1c8 | stack - 0xc8 | x16
  unsigned long v72; // stack - 0x1b0 | stack - 0x80 | stack - 0xb0 | x15 | x16 | x8
  unsigned long v73; // stack - 0xa0 | x20
  unsigned long v74; // stack - 0x98 | x1
  unsigned long v75; // q0 | q2 | stack - 0x170 | stack - 0x88 | x21
  unsigned long v76; // stack - 0x168 | stack - 0x80 | x0 | x1 | x8
  
  v1 = ((unsigned char *)a1)[0x82];
  if (2 <= v1) { // branch-flip
    if (v1 != 2) { // branch-flip
      v32 = dat_109781350;
      v33 = dat_109781358;
      v34 = dat_109781360;
      v23 = (char (*)[16])0x1097813b0;
    }
    else {
      v32 = dat_109781338;
      v33 = dat_109781340;
      v34 = dat_109781348;
      v23 = (char (*)[16])0x109781398;
    }
  }
  else if (v1) { // branch-flip
    v32 = dat_109781320;
    v33 = dat_109781328;
    v34 = dat_109781330;
    v23 = (char (*)[16])0x109781380;
  }
  else {
    v32 = dat_109781308;
    v33 = dat_109781310;
    v34 = dat_109781318;
    v23 = (char (*)[16])0x109781368;
  }
  v29 = *v23;
  v24 = *(unsigned long *)v23[1];
  v2 = ((unsigned char *)a1)[0x7e];
  v3 = ((char *)a1)[0x78];
  if ((((char *)a1)[0x81] != '\x01') || (*(long *)((long)a1 + 0x40) == -1)) {
    v13 = 0xff;
    v27 = ((long *)a1)[0xb];
    v26 = ((unsigned long *)a1)[0xc];
    if (v26 > 0xd) goto label_103e97c6c;
label_103e97c48:
    v20 = 0;
    v31 = NULL;
    v11 = v13;
  }
  else {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,(long *)((long)a1 + 0x40));
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v13,v75,v76);
    v38 = (undefined7)((unsigned long)v42 >> 8);
    v37 = CONCAT17((char)v42,v41);
    v40 = v44;
    v39 = v43;
    if (v12)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v12,1);
    v27 = ((long *)a1)[0xb];
    v26 = ((unsigned long *)a1)[0xc];
    if (0xe > v26) goto label_103e97c48;
label_103e97c6c:
    v25 = 0x636c617564652d66;
    v28 = (*(unsigned long *)(v27 + 0x10) & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)(v27 + 0x10) & 0xff00ff00ff00ff) << 8;
    v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
    v28 = v28 >> 0x20 | v28 << 0x20;
    if (v28 != 0x636c617564652d66) { // branch-flip
label_103e97cb4:
      v21 = -1;
      v22 = 1;
      if (v25 < v28)
        v22 = v21;
    }
    else {
      v25 = 0x2d6661626c652d35;
      v28 = (*(unsigned long *)(v27 + 0x16) & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)(v27 + 0x16) & 0xff00ff00ff00ff) << 8;
      v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
      v28 = v28 >> 0x20 | v28 << 0x20;
      if (v28 != 0x2d6661626c652d35) goto label_103e97cb4;
      v22 = 0;
    }
    v20 = v22 == 0;
    v31 = "claude-opus-4-8zed.devZedpayment required to use this language model; please upgrade your accountx-zed-expired-tokenx-zed-outdated-tokenZed rejected the credentials for this request.Not signed in to Zed.struct CloudApiErrorstruct CountResponseUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedfailed to acquire an LLM tokenfailed to build the LLM requestfailed to send the LLM requesta Display implementation returned an error unexpectedlyErrordescription() is deprecated; use Display\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n                                                                                                                                called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription() is deprecated; use Display";
    if (!v20)
      v31 = NULL;
    v11 = v13;
  }
  v4 = ((char *)a1)[0x79];
  v5 = ((char *)a1)[0x7a];
  v6 = ((char *)a1)[0x7b];
  v7 = ((char *)a1)[0x7c];
  v8 = ((char *)a1)[0x7d];
  v30 = __RINvMsq_NtCshxvaOLs88l5_5alloc4syncINtB6_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE15from_iter_exactINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2a_5slice4iter4IterNtCs6RTsA9wDec9_16cloud_llm_client20SupportedEffortLevelENCNvCsdzX1M7stki_21language_models_cloud14language_model0EEB4f_(((long *)a1)[6],((long *)a1)[6] + ((long *)a1)[7] * 0x28,((long *)a1)[7]);
  if (v1) { // branch-flip
label_103e97d1c:
    v19 = 1;
  }
  else {
    if (v26 != 0x11) { // branch-flip
      if (v26 != 0x10) { // branch-flip
        if (v26 != 0xf) goto label_103e97d1c;
        v19 = *(long *)(v27 + 0x10) == 0x6f2d656475616c63 && *(long *)(v27 + 0x17) == 0x352d352d7375706f;
      }
      else {
        v19 = *(long *)(v27 + 0x10) == 0x662d656475616c63 && *(long *)(v27 + 0x18) == 0x312d352d656c6261;
      }
    }
    else {
      if ((*(long *)(v27 + 0x10) == 0x6d2d656475616c63 && *(long *)(v27 + 0x18) == 0x2d352d736f687479) && *(char *)(v27 + 0x20) == '1') {
        v19 = 0;
        goto label_103e97e1c;
      }
      v19 = 0;
      if (*(long *)(v27 + 0x10) == 0x732d656475616c63 && *(long *)(v27 + 0x18) == 0x2d352d74656e6e6f)
        v19 = *(char *)(v27 + 0x20) == '5';
    }
    v19 = !v19;
  }
label_103e97e1c:
  v9 = ((char *)a1)[0x7f];
  v28 = ((unsigned long *)a1)[0xe];
  v12 = 0;
  v75 = 1;
  v76 = 0;
  v44 = 0x600000;
  v43 = 0x20;
  v41 = (undefined7)((unsigned long)&v12 >> 8);
  v13 = SUB81(&v12,0);
  v42 = (void *)0x109781510;
  if (__RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v27 + 0x10,v26,&v13)) // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrordescription() is deprecated; use Display\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n                                                                                                                                called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription() is deprecated; use Display",0x37,v18,0x1097813f8,0x109781540);
  else {
    *(unsigned long *)&v15[8] = v75;
    *(unsigned long *)v15 = v12;
    v72 = v76;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&v14,v15);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v13,(long)a1 + 0x10);
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v15,&v13);
    v41 = (undefined7)((unsigned long)((long)a1 + 0x58) >> 8);
    v13 = (char)((long)a1 + 0x58);
    v42 = __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v16,0x1093bf39a,&v13);
    v26 = ((unsigned long *)a1)[0xd];
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v12,v73,v74);
    if (v16)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v16,1);
    v27 = dat_1099fcbc0;
    v55 = dat_1097813f0;
    memcpy(&v54,&dat_1097813e0,0x10);
    v53 = dat_1097813d8;
    v52 = dat_1097813d0;
    v51 = dat_1097813c8;
    dat_1099fcbc0 += 1;
    if (0 <= v27) {
      v10 = v1 == 0 & v2;
      a0->field_0x48 = v71;
      a0->field_0x60 = v72;
      a0->field_0x38 = v14;
      a0->field_0x40 = v70;
      *&a0->field_0x50 = *(unsigned __int128 *)v15;
      a0->field_0x68 = v51;
      a0->field_0x70 = v52;
      a0->field_0x78 = v53;
      *&a0->field_0x80 = *(unsigned __int128 *)v54;
      a0->field_0x90 = v55;
      a0->field_0xc0 = v34;
      a0->field_0xb0 = v32;
      a0->field_0xb8 = v33;
      v35 = SUB168(v29,0);
      v36 = SUB168(v29,8);
      a0->field_0xd8 = v24;
      a0->field_0xc8 = v35;
      a0->field_0xd0 = v36;
      a0->field_0xa8 = v76;
      a0->field_0x98 = v12;
      a0->field_0xa0 = v75;
      a0->field_0x128 = v3;
      a0->field_0xe0 = v11;
      a0->field_0xf0 = CONCAT71(v40,v39);
      *(unsigned long *)a0->field_0xe1 = v37;
      *(unsigned long *)&a0->field_0xe1[8] = CONCAT17(v39,v38);
      a0->field_0x129 = v20;
      a0->field_0x30 = v47;
      a0->field_0x20 = 2;
      a0->field_0x28 = v46;
      a0->field_0x12a = v6;
      a0->field_0x12b = v7;
      a0->field_0x12c = v8;
      a0->field_0x108 = v31;
      a0->field_0x110 = 0xf;
      a0->field_0xf8 = SUB168(v30,0);
      a0->field_0x100 = SUB168(v30,8);
      a0->field_0x12d = v2;
      a0->field_0x12e = v1 <= 1 & v2;
      a0->field_0x12f = v10;
      a0->field_0x0 = v10;
      a0->field_0x130 = v5;
      a0->field_0x131 = v4;
      a0->field_0x132 = 1;
      a0->field_0x133 = v19;
      a0->field_0x134 = 1;
      a0->field_0x135 = v9;
      a0->field_0x136 = v1 & 1;
      a0->field_0x118 = v26;
      a0->field_0x120 = v26;
      *&a0->field_0x8 = dat_107e5d560;
      a0->field_0x18 = v28;
      v27 = dat_1099fcbc0;
      v69 = 0;
      v68 = 0;
      v67 = 0;
      v66 = 0x1000000;
      v63 = 0;
      v62 = 0;
      v17 = STATIC_INNER_SLICE;
      v61 = 0xff;
      v60 = 0xff;
      v59 = 0xff;
      v58 = v76;
      v57 = v75;
      v56 = v12;
      v50 = v72;
      v49 = *(unsigned long *)&v15[8];
      v48 = *(unsigned long *)v15;
      v45 = 2;
      v44 = 0;
      v43 = 0;
      v41 = 0;
      v13 = 0;
      dat_1099fcbc0 -= 1;
      LORelease();
      if (v27 == 1) {
        DataMemoryBarrier(2,1);
        v64 = v26;
        v65 = v26;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(&v17);
        return;
      }
      return;
    }
  }
  (*(void *)SoftwareBreakpoint(1,0x103e9818c))(); // jump-as-call
  return;
}
