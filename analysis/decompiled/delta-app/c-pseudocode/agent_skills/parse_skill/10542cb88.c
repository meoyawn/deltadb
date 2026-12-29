// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::parse_skill
// Address: 0x10542cb88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills11parse_skill(long *a0,char *a1,char *a2,unsigned long *a3) // return-dupe x4
{
  char v1; // w11
  bool v2; // tmpzr | zr
  long v3; // stack - 0x1e0 | x1 | x26 | x8 | x9
  bool v4; // tmpzr | zr
  char v5 [16]; // q1 | x1:x0
  char v6 [16]; // q0 | stack - 0x98 | stack - 0xa0
  char v7; // stack - 0x168 | w23
  char v8; // stack - 0x167 | w21
  unsigned int v9; // stack - 0x160 | w8
  unsigned long v10; // q0 | stack - 0x130 | stack - 0x1b0
  long v11; // d0 | stack - 0x1e0 | stack - 0x90 | x1 | x26
  bool v12; // tmpzr | w8 | zr
  long v13; // q0 | x1
  long v14; // stack - 0x208 | x10 | x8 | x9
  unsigned long v15; // x1 | x27 | x8
  long v16; // x8
  char *v17; // q0 | stack - 0x150 | stack - 0x158 | stack - 0x1d0 | stack - 0xc8 | x19 | x25 | x27 | x9
  long v18; // x1 | x9
  char *v19; // stack - 0x150 | x10 | x11 | x19 | x23 | x25 | x27 | x9
  char *v20; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0xd0 | stack - 0xd8 | x0 | x10 | x11 | x19 | x22 | x23 | x26 | x8 | x9
  char *v21; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x10 | x11 | x22 | x23 | x24 | x9
  bool v22; // w26
  char *v23; // stack - 0xd8 | x11 | x22 | x23 | x25 | x27 | x28 | x9
  unsigned long v24; // d1
  unsigned long v25; // q1
  char *v26; // stack - 0x1f0 | x2 | x25 | x27 | x8
  char *v27; // stack - 0x1e8 | x25 | x27 | x28 | x3 | x9
  char v28 [16]; // q0 | stack - 0x1d8 | stack - 0x80 | stack - 0x88 | stack - 0xd0 | x8
  long v29; // d0 | d1 | stack - 0x148 | stack - 0x1c8 | stack - 0xc0 | stack - 0xd0 | x1
  long v30; // q0 | q1 | stack - 0x140 | stack - 0x1c0 | stack - 0xb8 | stack - 0xc8 | x0
  unsigned long v31; // d0 | stack - 0x138 | stack - 0x1b8 | stack - 0xc0 | x25 | x8
  unsigned long v32; // d0 | stack - 0x128 | stack - 0x1a8
  unsigned long v33; // q0 | stack - 0x120 | stack - 0x1a0
  unsigned long v34; // d0 | stack - 0x118 | stack - 0x198
  unsigned long v35; // q0 | stack - 0x110 | stack - 0x190
  unsigned long v36; // d0 | stack - 0x108 | stack - 0x188
  unsigned long v37; // q0 | stack - 0x100 | stack - 0x180
  unsigned long v38; // d0 | stack - 0x178 | stack - 0xf8
  unsigned long v39; // q0 | stack - 0x170 | stack - 0xf0
  unsigned long v40; // stack - 0x168 | stack - 0xe8 | w21 | w23 | x8
  unsigned int v41; // stack - 0x15c
  char *v42; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0x200 | stack - 0xb0 | stack - 0xd0 | x0 | x1 | x10 | x11 | x19 | x23 | x25 | x27 | x28 | x8 | x9
  char *v43; // q0 | stack - 0x150 | stack - 0x1d0 | stack - 0xa8 | stack - 0xc8 | x24 | x25 | x9
  long v44; // d1 | stack - 0x148 | stack - 0x1c8 | stack - 0xa0 | stack - 0xc0
  long v45; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98 | stack - 0xb8 | x0
  unsigned long v46; // d0 | stack - 0x138 | stack - 0x1b8 | x25
  unsigned long v47; // q0 | stack - 0x130 | stack - 0x1b0
  unsigned long v48; // d0 | stack - 0x128 | stack - 0x1a8
  unsigned long v49; // q0 | stack - 0x120 | stack - 0x1a0
  unsigned long v50; // d0 | stack - 0x118 | stack - 0x198
  unsigned long v51; // q0 | stack - 0x110 | stack - 0x190
  unsigned long v52; // d0 | stack - 0x108 | stack - 0x188
  unsigned long v53; // q0 | stack - 0x100 | stack - 0x180
  unsigned long v54; // d0 | stack - 0x178 | stack - 0xf8
  unsigned long v55; // q0 | stack - 0x170 | stack - 0xf0
  unsigned long v56; // stack - 0x168 | stack - 0xe8 | x8
  char *v57; // stack - 0xe0 | x24
  char *v58; // stack - 0xd8 | x22 | x23 | x9
  char v59 [16]; // d0 | q0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d8 | stack - 0xc8 | stack - 0xd0
  unsigned long v60; // d1 | stack - 0x148 | stack - 0x1b8 | stack - 0x1c8 | stack - 0xa0 | stack - 0xc0 | x8
  long v61; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98 | stack - 0xb8 | x0
  char *v62; // d0 | stack - 0x158 | stack - 0xb0 | stack - 0xd0
  char *v63; // q0 | stack - 0x150 | stack - 0xa8 | stack - 0xc8
  long v64; // d1 | stack - 0x148 | stack - 0xa0 | stack - 0xc0
  long v65; // q1 | stack - 0x140 | stack - 0x98 | stack - 0xb8
  long v66; // d0 | stack - 0x1e0 | stack - 0x90
  long v67; // q0 | stack - 0x1d8 | stack - 0x88
  long v68; // stack - 0x1d0 | stack - 0x80 | x8
  
  __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(&v9,a1,a2);
  v21 = v42;
  v3 = CONCAT44(v41,v9);
  *(unsigned long *)&v59[8] = (long)v43;
  *(unsigned long *)v59 = (long)v42;
  v60 = v44;
  v61 = v45;
  if (v3 != -1) { // branch-flip
    v34 = v50;
    v35 = v51;
    v36 = v52;
    v37 = v53;
    v38 = v54;
    v39 = v55;
    v40 = v56;
    v31 = v46;
    v10 = v47;
    v32 = v48;
    v33 = v49;
    v29 = v44;
    v30 = v45;
    memcpy(&v28,&v59,0x10);
    if (v43) { // branch-flip
      if (0x41 <= v43) { // branch-flip
        v17 = "namespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome";
        v14 = 4;
        v19 = (char *)0x40;
      }
      else {
        v14 = 5;
        v17 = v43;
        v20 = v42;
        do {
          if (!v17) {
            v11 = v3;
            *(unsigned __int128 *)v5 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(v45,v46);
            if (v46 && SUB168(*(unsigned __int128 *)v5,8)) { // branch-flip
              if (v46 <= 0x400) {
                __RNvCswNYa5su7Pa_12agent_skills12skill_action(&v9,&v11);
                v14 = CONCAT44(v41,v9);
                *(unsigned long *)&v59[8] = (long)v43;
                *(unsigned long *)v59 = (long)v42;
                if (v14 == 2) {
                  *(char (*)[16])&a0[1] = *(unsigned __int128 *)v59;
                  a0[3] = v44;
                  a0[4] = v45;
                  *a0 = 2;
                  v60 = v44;
                  v61 = v45;
                  goto label_10542ce08;
                }
                v21 = NULL;
                v4 = 0;
                v27 = NULL;
                v60 = v31;
                v62 = v42;
                v63 = v43;
                v64 = v44;
                v65 = v45;
                v66 = v11;
                v67 = *(unsigned long *)v28;
                v68 = *(unsigned long *)&v28[8];
                *(long *)v59 = v29;
                *(long *)&v59[8] = v30;
                v17 = NULL;
                v19 = NULL;
                goto label_10542cea0;
              }
              v18 = 0x10910b021;
              v16 = 4;
              v14 = 0x400;
            }
            else {
              v14 = 0x10910b021;
              v18 = 0xb;
              v16 = 3;
            }
            a0[2] = v14;
            a0[3] = v18;
            a0[4] = 0xb;
            *a0 = 2;
            a0[1] = v16;
            goto label_10542ce08;
          }
          v19 = &v20[1];
          v1 = *v20;
          v17 = &v17[-1];
          v20 = v19;
        } while ((v1 == '-' || 0xffffffe5 < (unsigned int)(unsigned char)v1 - 0x7b) || 0xfffffff5 < (unsigned int)(unsigned char)v1 - 0x3a);
      }
    }
    else {
      v19 = "namespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome";
      v14 = 3;
      v17 = (char *)0x4;
    }
    a0[2] = (long)v19;
    a0[3] = (long)v17;
    a0[4] = 4;
    *a0 = 2;
    a0[1] = v14;
label_10542ce08:
    if (v3)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
    if (v29)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v29,1);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&v10);
    v13 = *a3;
    v15 = v13 ^ 0x8000000000000000;
    if (0 <= v13)
      v15 = 2;
    if (!v15)
      return;
  }
  else {
    *(char (*)[16])&a0[1] = *(unsigned __int128 *)v59;
    a0[3] = v44;
    a0[4] = v45;
    *a0 = 2;
    v13 = *a3;
    v15 = v13 ^ 0x8000000000000000;
    if (0 <= v13)
      v15 = 2;
    if (!v15)
      return;
  }
  if (v15 == 1) {
    a3 = &a3[1];
    v13 = *a3;
  }
  if (v13) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[1],v13,1);
    return;
  }
  return;
label_10542cea0:
  do {
    v20 = v21;
    if (v21 <= v58) { // branch-flip
      v23 = &v57[(long)v21];
      v20 = v58;
      if ((unsigned long)(v58 - v21) <= 0xf) {
        v15 = 0;
        if (v58 != v21) {
          do {
            if (v23[v15] == '\n') goto label_10542cf78;
            v15 += 1;
          } while (v58 - v21 != v15);
        }
        goto label_10542d014;
      }
      *(unsigned __int128 *)v5 = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,&v57[(long)v21],v58 - v21);
      v15 = SUB168(*(unsigned __int128 *)v5,8);
      if (SUB168(*(unsigned __int128 *)v5,0) != 1) goto label_10542d014;
label_10542cf78:
      v20 = &v21[v15];
      v21 = &v20[1];
      if ((v58 <= v20) || (v23[v15] != '\n')) goto label_10542cea0;
      v22 = 0;
      v3 = v21 - v19;
      v20 = v21;
      v23 = v21;
    }
    else {
label_10542d014:
      v21 = v20;
      if (v58 == v19) break;
      v22 = 1;
      v3 = v58 - v19;
      v20 = v19;
      v23 = v58;
    }
    if ((v3) && (v18 = v3 - (unsigned long)((&v57[(long)v23])[-1] == '\n'), v18)) {
      v23 = &v17[v18 - (unsigned long)((&v57[(long)v19])[v18 + -1] == '\r')];
      v18 = v23 - v17;
      if (v17 <= v23) goto label_10542cfd4;
label_10542d1b0:
      a2 = v23;
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58,v17,a2,0x1098b9eb0);
      v42 = v19;
      v21 = v57;
      goto label_10542d1cc;
    }
    v18 = 0;
    v23 = v17;
label_10542cfd4:
    if ((v58 < v23) || ((v17 != v58 && (((v17 && (v57[(long)v17] <= '\xbf')) || ((v23 != v58 && (v57[(long)v23] <= '\xbf')))))))) goto label_10542d1b0;
    v19 = &v17[v3];
    v12 = SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(&v57[(long)v17],v18),8) == 0;
    if (!v12)
      v27 = v23;
    v2 = (bool)(v12 | v4);
    if (!v12)
      v4 = 1;
    if (!v2)
      v26 = v17;
    v17 = v19;
    v19 = v20;
  } while (!v22);
  if (v4) {
    if (((v58 < v27) || (v15 = v27 - v26, v27 < v26)) || ((v26 != v58 && (((v26 && (v57[(long)v26] <= '\xbf')) || ((v27 != v58 && (v57[(long)v27] <= '\xbf')))))))) {
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v21 = &v57[(long)v26];
  }
  else {
    v15 = 0;
    v21 = (char *)0x1;
  }
  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCswNYa5su7Pa_12agent_skills(&v9,v15,0,1,1);
  v17 = v42;
  if (CONCAT44(v41,v9) != 1) { // branch-flip
    v19 = v43;
    if (v15)
      memcpy(v43,v21,v15);
    v7 = (char)v40;
    v8 = ((char *)&v40)[1];
    v20 = &a2[-(long)v58];
    if (v20) {
      if (a2 <= v20) goto label_10542d0f8;
      if (a1[(long)v20] <= '\xbf') {
        do {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,0,v20,0x1098b9c50);
label_10542d0f8:
          ;
        } while (v58);
      }
    }
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCswNYa5su7Pa_12agent_skills(&v9,v20,0,1,1);
    if (!(v9 & 1)) {
      if (a2 != v58)
        memcpy(v43,a1,(unsigned long)v20);
      a0[5] = v66;
      a0[6] = v67;
      a0[8] = *(unsigned long *)v59;
      a0[9] = *(unsigned long *)&v59[8];
      v13 = a3[1];
      v24 = a3[2];
      v25 = a3[3];
      a0[0x11] = *a3;
      a0[0x12] = v13;
      a0[0x13] = v24;
      a0[0x14] = v25;
      *(unsigned long *)&v5[8] = (unsigned long)v63;
      *(unsigned long *)v5 = (unsigned long)v62;
      *(unsigned long *)&v6[8] = v65;
      *(unsigned long *)v6 = v64;
      *(char (*)[16])&a0[3] = *(unsigned __int128 *)v6;
      a0[7] = v68;
      a0[0x15] = a3[4];
      *(char (*)[16])&a0[1] = *(unsigned __int128 *)v5;
      *a0 = v14;
      a0[10] = v60;
      a0[0xb] = (long)v17;
      a0[0xc] = (long)v19;
      a0[0xd] = v15;
      a0[0xe] = (long)v42;
      a0[0xf] = (long)v43;
      a0[0x10] = (long)v20;
      *(char *)&a0[0x16] = v7;
      ((char *)a0)[0xb1] = v8;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&v10);
      return;
    }
  }
  else {
label_10542d1cc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v43);
    v42 = a2;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v43);
  v57 = v21;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58);
}
