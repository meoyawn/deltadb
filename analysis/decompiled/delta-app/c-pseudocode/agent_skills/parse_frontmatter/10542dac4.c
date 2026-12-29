// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::parse_frontmatter
// Address: 0x10542dac4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(char (*a0)[16],unsigned long a1,unsigned long a2) // return-dupe x4
{
  unsigned long *v1; // x27
  char v2; // w8
  char v3 [16]; // stack - 0x168 | x1:x0
  unsigned long v4; // stack - 0x1d0 | stack - 0x1d8 | x8
  unsigned long *v5; // stack - 0x1c8 | x26 | x28 | x8
  long v6; // stack - 0x1d0 | stack - 0x1d8 | x8
  unsigned long *******v7; // d0 | stack - 0x140 | x8
  unsigned long *v8; // q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b8 | x22 | x24
  long v9; // d0 | stack - 0x108 | x8
  unsigned long *******v10; // d0 | stack - 0x140 | stack - 0x180 | x21 | x8
  unsigned long v11; // stack - 0x88
  char v12 [17]; // stack - 0x71
  short *v13; // stack - 0x1b0 | x0 | x21
  unsigned long *v14; // stack - 0x178 | x0 | x20
  unsigned long *v15; // x1 | x20 | x26
  unsigned long *******v16; // stack - 0x180 | x21
  long v17; // stack - 0x1c0 | x22
  unsigned long *v18; // q0 | stack - 0x100 | stack - 0x1a8 | stack - 0x1b8 | x1 | x20 | x22 | x24 | x26
  unsigned long *v19; // x23 | x28
  unsigned long *v20; // stack - 0x1c8 | x23 | x26 | x28 | x8
  undefined8 v21; // d0 | ram 0x106fe7210 | ram 0x107e21ea0 | stack - 0x170 | x23
  unsigned long *v22; // q0 | stack - 0x100 | x22 | x24
  unsigned long *v23; // q0 | stack - 0x100 | stack - 0x1a8 | x22 | x24
  unsigned long *v24; // stack - 0x1c8 | x23 | x26 | x28 | x8
  unsigned long v25; // q0 | ram 0x106fe7218 | ram 0x107e21ea8
  unsigned long *v26; // stack - 0x1c8 | x26 | x28 | x8
  long v27; // stack - 0x1c0 | x22
  short *v28; // stack - 0x1b0 | x0 | x21
  unsigned long v29; // stack - 0x1a8 | x24
  unsigned long *v30; // q0 | stack - 0x138 | stack - 0x178 | x20
  char v31 [16]; // q1 | stack - 0x128 | stack - 0x130 | stack - 0x170 | x23
  char v32 [16]; // q0 | stack - 0x120 | stack - 0x160
  unsigned long v33; // stack - 0x110 | stack - 0x150 | x8
  unsigned long *v34; // q0 | stack - 0x138
  unsigned long v35; // stack - 0x130
  unsigned long v36; // stack - 0x128
  char v37 [16]; // q0 | stack - 0x120
  unsigned long v38; // stack - 0x110 | x8
  unsigned long *v39; // q0 | stack - 0x100 | x22 | x24
  unsigned long v40; // d1 | stack - 0xf8
  unsigned long v41; // q1 | stack - 0xf0
  char v42 [16]; // q0 | stack - 0xe8
  char v43 [16]; // q1 | stack - 0xd8
  unsigned long v44; // d0 | stack - 0xc8
  unsigned long v45; // q0 | stack - 0xc0
  unsigned long v46; // d1 | stack - 0xb8
  unsigned long v47; // q1 | stack - 0xb0
  unsigned long v48; // d0 | stack - 0xa8
  unsigned long v49; // q0 | stack - 0xa0
  unsigned long v50; // d1 | stack - 0x98
  unsigned long v51; // q1 | stack - 0x90
  unsigned long v52; // stack - 0x80
  
  *(unsigned __int128 *)v3 = __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(a1,a2);
  v15 = SUB168(*(unsigned __int128 *)v3,8);
  v13 = SUB168(*(unsigned __int128 *)v3,0);
  if (((unsigned long *)0x3 <= v15) && (*v13 == 0x2d2d && *(char *)&v13[1] == '-')) {
    v17 = 0;
    v19 = NULL;
    v6 = 0;
    v26 = (unsigned long *)0x8;
    v27 = 0;
    do {
      if (*(char *)((long)v13 + (long)v19) == '\n' && (unsigned long *)((long)v19 + 4U) <= v15) {
        v18 = (unsigned long *)((long)v15 - 4U);
        if ((unsigned long *)0xfffffffffffffffc <= v19) goto label_10542de58;
        if (*(undefined3 *)((long)v13 + (long)v19 + 1) == 0x2d2d2d) {
          v18 = v15;
          if ((unsigned long *)((long)v15 - 4U) != v19) {
            v2 = *(char *)((long)v13 + (long)v19 + 4);
            v18 = (unsigned long *)((long)v19 + 5);
            if (v2 != '\n') {
              if (((v15 <= v18) || (v2 != '\r')) || (*(char *)((long)v13 + (long)v19 + 5) != '\n')) goto label_10542db80;
              v18 = (unsigned long *)((long)v19 + 6);
            }
          }
          if (v17 == v6)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v6);
          v26[v17] = (unsigned long)v18;
          v17 += 1;
          v27 = v17;
        }
      }
label_10542db80:
      v5 = v26;
      v4 = v6;
      v19 = (unsigned long *)((long)v19 + 1);
    } while (v15 != v19);
    if (!v17) {
      *a0 = dat_107dbc6c0;
      if (!v6)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v6 << 3,8);
      return;
    }
    v1 = &v26[v17];
    v22 = NULL;
    v20 = v26;
label_10542dc48:
    v24 = v20;
    while( true ) {
      v19 = &v20[1];
      v23 = (unsigned long *)*v20;
      if (v23) {
        if (v15 <= v23) { // branch-flip
          if (v15 != v23) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
        }
        else if (*(char *)((long)v13 + (long)v23) <= '\xbf') {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
        }
      }
      v8 = (unsigned long *)0x8000000000000000;
      v28 = v13;
      v29 = v23;
      __RNvXs_NtCs1zTTHmHUWdm_13serde_yaml_ng2deNtB4_12DeserializerNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&v7,&v8);
      if (v7 != (unsigned long *******)0xffffffffffffffff) break;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&v8);
      v20 = v19;
      v24 = v19;
      if (v19 == v1) {
        if (v4)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
        v18 = v22;
        if (v22) goto label_10542dd64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,1);
        if (!v14) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
        }
        *v14 = dat_1090fb965;
        v14[1] = dat_1090fb96d;
        v14[2] = dat_1090fb975;
        v14[3] = dat_1090fb97d;
        v16 = (unsigned long *******)0x20;
        v21 = 0x20;
        goto label_10542de0c;
      }
    }
    *(unsigned long *)&v31[8] = v36;
    *(unsigned long *)v31 = v35;
    v10 = v7;
    v30 = v34;
    memcpy(&v32,&v37,0x10);
    v33 = v38;
    v11 = 0x1090fb8b0;
    v52 = 0x10;
    v7 = (unsigned long *******)0x1098b9e00;
    v34 = (unsigned long *)0x5;
    __RINvMNtCs1zTTHmHUWdm_13serde_yaml_ng2deNtB3_12Deserializer2deNtCswNYa5su7Pa_12agent_skills16SkillFrontmatterNCINvXs0_B3_BB_NtNtCslyhr8wrNgdB_10serde_core2de12Deserializer18deserialize_structNtNvXNvBZ_s_1__BX_NtB1Z_11Deserialize11deserialize9___VisitorE0EBZ_(&v9,&v10,&v11,&v7);
    if (v9 == -1) goto label_10542dd04;
    if (!v23) {
label_10542de7c:
      *(unsigned long *)a0[4] = v44;
      *(unsigned long *)&a0[4][8] = v45;
      *(unsigned long *)a0[5] = v46;
      *(unsigned long *)&a0[5][8] = v47;
      *(unsigned long *)a0[6] = v48;
      *(unsigned long *)&a0[6][8] = v49;
      *(unsigned long *)a0[7] = v50;
      *(unsigned long *)&a0[7][8] = v51;
      *(long *)*a0 = v9;
      *(unsigned long **)&(*a0)[8] = v39;
      *(unsigned long *)a0[1] = v40;
      *(unsigned long *)&a0[1][8] = v41;
      a0[2] = *(unsigned __int128 *)v42;
      a0[3] = *(unsigned __int128 *)v43;
      *(long *)a0[8] = (long)v13 + (long)v23;
      *(long *)&a0[8][8] = (long)v15 - (long)v23;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&v8);
      if (v4)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
      if (!v22)
        return;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v22);
      return;
    }
    if (v15 <= v23) { // branch-flip
      if (v15 == v23) goto label_10542de7c;
    }
    else if ('\xc0' <= *(char *)((long)v13 + (long)v23)) goto label_10542de7c;
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,v23,v15,0x1098b9e50);
    v18 = v23;
label_10542de58:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail((long)v19 + 1,(long)v19 + 4,v15,0x1098b9e68);
    goto label_10542de70;
  }
  v21 = dat_106fe7210;
  v25 = dat_106fe7218;
label_10542db24:
  *(unsigned long *)*a0 = v21;
  *(unsigned long *)&(*a0)[8] = v25;
  return;
label_10542dd04:
  v18 = v39;
  if (v22)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v22);
  v20 = &v24[1];
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng2de12DeserializerECswNYa5su7Pa_12agent_skills(&v8);
  v22 = v18;
  if (v20 == v1) goto label_10542dd28;
  goto label_10542dc48;
label_10542dd28:
  if (v4) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 << 3,8);
    v23 = v18;
  }
  else {
label_10542de70:
    v23 = v18;
  }
label_10542dd64:
  v10 = NULL;
  v30 = (unsigned long *)0x1;
  *(unsigned long *)&v3[8] = 0;
  *(unsigned long *)v3 = *(unsigned long *)&v31[8];
  *(unsigned __int128 *)v31 = *(unsigned __int128 *)v3 << 0x40;
  v35 = 0x60000020;
  v7 = (unsigned long *******)&v10;
  v34 = (unsigned long *)0x1098b9fb0;
  v8 = v18;
  if (__RNvXs4_NtCs1zTTHmHUWdm_13serde_yaml_ng5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v8,&v7)) {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,v12,0x1098b9f00,0x1098b9fe0);
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v13,v15,0,v23,0x1098b9de8);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x20);
  }
  v14 = v30;
  v16 = v10;
  v21 = *(unsigned long *)v31;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5error5ErrorECswNYa5su7Pa_12agent_skills(v18);
label_10542de0c:
  *(unsigned long ********)a0[1] = v16;
  *(unsigned long **)&a0[1][8] = v14;
  *(unsigned long *)a0[2] = v21;
  v21 = dat_107e21ea0;
  v25 = dat_107e21ea8;
  goto label_10542db24;
}
