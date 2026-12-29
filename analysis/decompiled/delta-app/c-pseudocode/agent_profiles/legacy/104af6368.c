// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::legacy::parse_profile_file
// Address: 0x104af6368; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCshTRkAf01xzq_14agent_profiles6legacy18parse_profile_file(struct_17 *a0,unsigned long a1,unsigned long a2)
{
  char v1 [16]; // q0 | stack - 0x1a0 | stack - 0x80
  char v2; // stack - 0x238 | w24
  unsigned long v3; // q0 | stack - 0x128 | stack - 0x2a8 | x22 | x25
  void *v4; // d1 | stack - 0x120 | stack - 0x2a0 | x26 | x9
  unsigned long v5; // d0 | q0 | stack - 0x110 | stack - 0x290 | x24 | x28
  unsigned long v6; // d0 | stack - 0x100 | stack - 0x108 | stack - 0x280 | stack - 0x2d0 | x21 | x24 | x8
  unsigned long v7; // q0 | stack - 0x278 | stack - 0xf0 | stack - 0xf8 | x23 | x27 | x28
  unsigned long v8; // d1 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  unsigned long v9; // d0 | q1 | stack - 0x268 | stack - 0xe8 | x1 | x20
  unsigned long v10; // d0 | q0 | stack - 0x260 | stack - 0xe0 | x0
  unsigned long v11; // q0 | stack - 0x258 | stack - 0xd8 | x1 | x9
  unsigned long v12; // stack - 0x128 | stack - 0x148 | x11 | x22 | x23 | x8 | x9
  unsigned long *v13; // d0 | stack - 0x250 | stack - 0xd0 | x10 | x9
  char v14 [24]; // stack - 0x190
  char v15 [8]; // stack - 0x220
  unsigned long *v16; // stack - 0x118 | stack - 0x138 | stack - 0x2b8 | x0 | x20 | x8
  void *v17; // x0 | x22
  unsigned long v18; // d0 | stack - 0x100 | stack - 0x130 | stack - 0x2b0 | x21 | x24
  unsigned long *v19; // d0 | q1 | stack - 0x118 | stack - 0x298 | x1 | x20 | x23
  unsigned long v20; // d0 | stack - 0x130 | stack - 0x148 | stack - 0x1a8 | stack - 0x220 | stack - 0x2c8 | stack - 0xf8 | x23
  unsigned long v21; // q0 | stack - 0x140 | stack - 0x2c0 | x25 | x27
  unsigned long v22; // q0 | stack - 0x248 | stack - 0xc8 | x10 | x9
  unsigned long v23; // d0 | stack - 0x240 | stack - 0xc0 | x8
  unsigned long v24; // q0 | stack - 0x238 | stack - 0xb8 | w24
  unsigned long v25; // d0 | stack - 0x140 | stack - 0x230
  unsigned long *v26; // q0 | stack - 0x138 | stack - 0x228
  unsigned long v27; // q0 | stack - 0x140 | stack - 0x218 | stack - 0x2c0 | x25
  unsigned long *v28; // stack - 0x138 | stack - 0x210 | stack - 0x2b8 | x8
  unsigned long v29; // d0 | stack - 0x130 | stack - 0x208 | stack - 0x2b0 | x24
  long v30; // q0 | stack - 0x128 | stack - 0x200 | stack - 0x2a8 | x22 | x25
  void *v31; // d1 | stack - 0x120 | stack - 0x1f8 | stack - 0x2a0 | x26 | x9
  unsigned long *v32; // d0 | q1 | stack - 0x118 | stack - 0x1f0 | stack - 0x298 | x1 | x20
  unsigned long v33; // d0 | q0 | stack - 0x110 | stack - 0x1e8 | stack - 0x290 | x24 | x28
  long v34; // q0 | stack - 0x108 | stack - 0x1e0 | stack - 0x288 | stack - 0x2d0 | x24 | x8 | x9
  unsigned long v35; // d1 | stack - 0x1c8 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  unsigned long v36; // stack - 0x148 | stack - 0x1c0 | x22
  unsigned long v37; // d0 | stack - 0x1b8 | stack - 0x230
  unsigned long *v38; // q0 | stack - 0x1b0 | stack - 0x228
  unsigned long v39; // stack - 0x130 | stack - 0x1a8 | x23
  char v40; // stack - 0x178 | stack - 0x238 | w24
  unsigned long v41; // d0 | stack - 0x140 | stack - 0x170
  unsigned long *v42; // q0 | stack - 0x138 | stack - 0x168
  unsigned long v43; // d1 | stack - 0x130 | stack - 0x160
  unsigned long v44; // q1 | stack - 0x128 | stack - 0x158
  unsigned long v45; // d0 | q0 | stack - 0x140 | stack - 0x170 | stack - 0x2c0 | x25
  unsigned long *v46; // d0 | q0 | stack - 0x138 | stack - 0x168 | stack - 0x250 | stack - 0x2b8 | stack - 0xd0 | x10 | x8 | x9
  unsigned long v47; // d0 | d1 | q0 | stack - 0x130 | stack - 0x160 | stack - 0x248 | stack - 0x2b0 | stack - 0xc8 | x10 | x23 | x24 | x9
  unsigned long v48; // d0 | q0 | q1 | stack - 0x128 | stack - 0x148 | stack - 0x158 | stack - 0x2a8 | x11 | x22 | x25 | x9
  void *v49; // d0 | d1 | q0 | stack - 0x120 | stack - 0x2a0 | x26 | x9
  unsigned long *v50; // d0 | q0 | q1 | stack - 0x118 | stack - 0x250 | stack - 0x298 | stack - 0xd0 | x1 | x10 | x20 | x9
  unsigned long v51; // d0 | q0 | stack - 0x110 | stack - 0x248 | stack - 0x290 | stack - 0xc8 | x10 | x24 | x28 | x9
  unsigned long v52; // d0 | q0 | stack - 0x108 | stack - 0x240 | stack - 0x288 | stack - 0x2d0 | stack - 0xc0 | x24 | x8 | x9
  unsigned long v53; // d0 | stack - 0x100 | stack - 0x280 | x21
  unsigned long v54; // q0 | stack - 0x278 | stack - 0xf8 | x23
  unsigned long v55; // d0 | d1 | stack - 0x270 | stack - 0xf0 | x27 | x28 | x8
  unsigned long v56; // d0 | q0 | q1 | stack - 0x268 | stack - 0xe8 | x1 | x20
  unsigned long v57; // d0 | q0 | stack - 0x260 | stack - 0xe0 | x0
  unsigned long v58; // q0 | stack - 0x258 | stack - 0xd8 | x1 | x9
  unsigned long *v59; // d0 | stack - 0x250 | stack - 0xd0
  unsigned long v60; // q0 | stack - 0x248 | stack - 0xc8
  unsigned long v61; // d0 | stack - 0x240 | stack - 0xc0
  unsigned long v62; // q0 | stack - 0x238 | stack - 0xb8
  unsigned long v63; // d0 | stack - 0xb0
  unsigned long v64; // q0 | stack - 0xa8
  unsigned long v65; // d0 | stack - 0xa0
  unsigned long v66; // q0 | stack - 0x98
  unsigned long v67; // d0 | stack - 0x90
  unsigned long v68; // q0 | stack - 0x88
  long v69; // d0 | stack - 0x128 | stack - 0x80
  void *v70; // q0 | stack - 0x120 | stack - 0x78
  
  if (a2 <= 0x100000) {
    __RINvXs4_NtCsaxfp2fnB50Q_4toml2deNtB6_12DeserializerNtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_structNtNvXNvNtCshTRkAf01xzq_14agent_profiles6legacy1__NtB1Z_21LegacyProfileSettingsNtBP_11Deserialize11deserialize9___VisitorEB21_(&v12,a1,a2,0x1086b8db7,0x15,0x10987a9a8,7);
    v20 = v12;
    if (v12 == 0xfffffffffffffffe) {
      v7 = v55;
      v20 = v54;
      v18 = v53;
      v6 = v52;
      v5 = v51;
      v16 = v50;
      v4 = v49;
      v3 = v48;
      if (0 <= (long)v50) { // branch-flip
        if (!v50) {
          v17 = (void *)0x1;
label_104af66c0:
          if (v3)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
          if (v20 - 1 <= 0xfffffffffffffffd)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v20,1);
          if (v18) {
            v19 = (unsigned long *)(v6 + 8);
            do {
              if (v19[-1])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v19,v19[-1],1);
              v19 = &v19[3];
              v18 -= 1;
            } while (v18);
          }
          if (v5)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5 * 0x18,8);
          a0->field_0x10 = v16;
          *(void **)a0->field_0x18 = v17;
          a0->field_0x20 = (unsigned long)v16;
          a0->field_0x0 = dat_107e252d0;
          *(unsigned long *)a0->field_0x8 = dat_107e252d8;
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v21 = 1;
        v17 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,1);
        if (v17) {
          memcpy(v17,v4,(unsigned long)v16);
          goto label_104af66c0;
        }
      }
      else {
        v21 = 0;
        v20 = v12;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v21,v16);
    }
    v11 = v58;
    v10 = v57;
    v9 = v56;
    v8 = v55;
    v7 = v54;
    v6 = v53;
    v5 = v51;
    v19 = v50;
    v4 = v49;
    v3 = v48;
    v18 = v47;
    v16 = v46;
    v21 = v45;
    v13 = v59;
    v22 = v60;
    v23 = v61;
    v24 = v62;
    if ((v53 != 0xffffffffffffffff) && (v56 != 0xffffffffffffffff)) {
      *(unsigned long *)a0->field_0x8 = 0x8000000000000001;
      a0->field_0x0 = 0xfffffffffffffffe;
    }
    else {
      if ((v56 == 0xffffffffffffffff) || (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshTRkAf01xzq_14agent_profiles(v57,v58),8))) {
        __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringNtNtCshTRkAf01xzq_14agent_profiles6legacy19LegacyModelSettingsE6removeeEB1x_(&v12,&v13,0x1086b8eb7,3);
        v36 = v12;
        if (v12 != 0xffffffffffffffff) { // branch-flip
          v25 = v45;
          v26 = v46;
          v69 = v48;
          v70 = v49;
          v20 = v47;
        }
        else {
          v20 = 0xffffffffffffffff;
        }
        v27 = v21;
        v29 = v18;
        v30 = v3;
        v28 = v16;
        v31 = v4;
        v2 = (char)v24;
        v32 = v19;
        v33 = v5;
        v34 = v52;
        v35 = v8;
        v52 = v23;
        if (!v13)
          v52 = 0;
        v12 = v13 != NULL;
        v45 = 0;
        v46 = v13;
        v47 = v22;
        v49 = NULL;
        v50 = v13;
        v51 = v22;
        v48 = v12;
        __RINvXs1o_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB7_8BTreeMapNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB19_B1u_EE9from_iterINtNtNtB2K_8adapters3map3MapINtB7_8IntoIterB19_NtNtB1y_6legacy19LegacyModelSettingsENCNvB4L_18parse_profile_files0_0EEB1y_(v14,&v12);
        v40 = v2;
        v37 = v25;
        v38 = v26;
        *(unsigned long *)&v1[8] = (unsigned long)v70;
        *(unsigned long *)v1 = v69;
        v39 = v20;
        __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file24resolve_profile_settings(&v12,v15);
        v41 = v45;
        v42 = v46;
        v43 = v47;
        v44 = v48;
        if (v12 != 0xfffffffffffffffe) {
          a0->field_0x88 = v61;
          a0->field_0x90 = v62;
          a0->field_0x98 = v63;
          a0->field_0xa0 = v64;
          a0->field_0xa8 = v65;
          a0->field_0xb0 = v66;
          a0->field_0xb8 = v67;
          a0->field_0xc0 = v68;
          a0->field_0x48 = v53;
          a0->field_0x50 = v54;
          a0->field_0x58 = v55;
          a0->field_0x60 = v56;
          a0->field_0x68 = v57;
          a0->field_0x70 = v58;
          a0->field_0x78 = (unsigned long)v59;
          a0->field_0x80 = v60;
          a0->field_0x28 = (unsigned long)v49;
          a0->field_0x30 = (unsigned long)v50;
          a0->field_0x38 = v51;
          a0->field_0x40 = v52;
          *(unsigned long *)a0->field_0x8 = v45;
          a0->field_0x10 = v46;
          *(unsigned long *)a0->field_0x18 = v47;
          a0->field_0x20 = v48;
          a0->field_0xc8 = v9;
          a0->field_0xd0 = v10;
          a0->field_0xd8 = v11;
          a0->field_0x0 = v12;
          return;
        }
        a0->field_0x8[0] = (char)v45;
        a0->field_0x8[1] = (char)((unsigned long)v45 >> 8);
        a0->field_0x8[2] = (char)((unsigned long)v45 >> 0x10);
        a0->field_0x8[3] = (char)((unsigned long)v45 >> 0x18);
        a0->field_0x8[4] = (char)((unsigned long)v45 >> 0x20);
        a0->field_0x8[5] = (char)((unsigned long)v45 >> 0x28);
        a0->field_0x8[6] = (char)((unsigned long)v45 >> 0x30);
        a0->field_0x8[7] = (char)((unsigned long)v45 >> 0x38);
        a0->field_0x10 = v46;
        a0->field_0x18[0] = (char)v47;
        a0->field_0x18[1] = (char)(v47 >> 8);
        a0->field_0x18[2] = (char)(v47 >> 0x10);
        a0->field_0x18[3] = (char)(v47 >> 0x18);
        a0->field_0x18[4] = (char)(v47 >> 0x20);
        a0->field_0x18[5] = (char)(v47 >> 0x28);
        a0->field_0x18[6] = (char)(v47 >> 0x30);
        a0->field_0x18[7] = (char)(v47 >> 0x38);
        a0->field_0x20 = v48;
        a0->field_0x0 = 0xfffffffffffffffe;
        if (v9 == 0xffffffffffffffff)
          return;
        if (!v9)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v9,1);
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1);
      if (!v16) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *(unsigned short *)&v16[2] = 0x656c;
      *v16 = dat_1086b8df6;
      v16[1] = dat_1086b8dfe;
      a0->field_0x8[0] = dat_1086b8d40;
      a0->field_0x8[1] = dat_1086b8d41;
      a0->field_0x8[2] = dat_1086b8d42;
      a0->field_0x8[3] = dat_1086b8d43;
      a0->field_0x8[4] = dat_1086b8d44;
      a0->field_0x8[5] = dat_1086b8d45;
      a0->field_0x8[6] = dat_1086b8d46;
      a0->field_0x8[7] = dat_1086b8d47;
      a0->field_0x10 = (unsigned long *)dat_1086b8d48;
      *(unsigned long **)a0->field_0x18 = v16;
      a0->field_0x20 = 0x12;
      a0->field_0x0 = 0xfffffffffffffffe;
    }
    if (v20 - 1 < 0xfffffffffffffffe)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v20,1);
    if (v18 - 1 < 0xfffffffffffffffe)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v18,1);
    if ((v19 != (unsigned long *)0xffffffffffffffff) && (v19))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v19,1);
    if ((v6 != 0xffffffffffffffff) && (v6))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v9,1);
    if (!v13)
      v52 = 0;
    else {
      v45 = 0;
      v46 = v13;
      v47 = v22;
      v49 = NULL;
      v50 = v13;
      v51 = v22;
      v52 = v23;
    }
    v12 = v13 != NULL;
    v48 = v12;
    __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1w_(&v12);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1);
  if (v16) {
    *(unsigned int *)&v16[1] = 0x656c6966;
    *v16 = dat_1086b8eab;
    a0->field_0x10 = v16;
    *(unsigned long *)a0->field_0x18 = dat_1086b8d50;
    a0->field_0x20 = dat_1086b8d58;
    a0->field_0x0 = dat_107ddb6e0;
    *(unsigned long *)a0->field_0x8 = dat_107ddb6e8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
}
