// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::registry::RegistryIndex>::parse
// Address: 0x103649830; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5parse(struct_11 *a0,long a1,long *a2) // return-dupe x4
{
  char v1; // w8 | w9
  long *v2; // x25 | x8
  unsigned long *v3; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x22 | x26 | x9
  unsigned long v4; // x19 | x2 | x23 | x8
  unsigned short v5; // tmp
  long v6; // x20 | x8
  char v7 [16]; // d0 | q0 | stack - 0x308 | stack - 0x310 | stack - 0x498 | stack - 0x4b8 | stack - 0x4c0
  char v8 [16]; // d0 | q0 | stack - 0x308 | stack - 0x360 | x1:x0
  char v9 [16]; // q0 | stack - 0x4e0 | x1
  unsigned long *v10; // stack - 0x578 | stack - 0x80 | x24 | x8
  long *v11; // stack - 0x318 | x20 | x21 | x8
  unsigned int v12; // stack - 0xa0 | w8
  long v13; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x21 | x22 | x26 | x27 | x8 | x9
  long *v14; // d1 | stack - 0x2f8 | stack - 0x318 | stack - 0x370 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x1 | x10 | x20 | x23 | x27 | x8 | x9
  long *v15; // d0 | stack - 0x500 | stack - 0x98 | x0 | x19 | x26
  char v16 [16]; // q0 | ram 0x1096f24c8 | stack - 0x530 | x19 | x21 | x22 | x9
  long v17; // stack - 0x4a8
  char v18 [280]; // stack - 0x1b8
  unsigned long v19; // d0 | stack - 0x2d0
  long v20; // stack - 0x548 | x8
  int v21; // w0
  struct_12 *v22; // x0 | x20
  long *v23; // stack - 0x598 | stack - 0x98 | x0 | x21 | x9
  undefined8 v24; // stack - 0x528 | x19 | x2
  unsigned long v25; // stack - 0x560 | x19 | x20 | x24 | x8
  long *v26; // stack - 0x2f8 | x21 | x25 | x8
  unsigned long v27; // x19 | x9
  long *v28; // x21
  long *v29; // stack - 0x78 | x19 | x21 | x22
  long *v30; // stack - 0x2f8 | stack - 0x318 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x10 | x22 | x23 | x27
  unsigned long *v31; // stack - 0x568 | stack - 0x578 | stack - 0x80 | x21 | x24 | x8
  unsigned long *v32; // stack - 0x568 | x21 | x24
  long v33; // stack - 0x538 | x19 | x24
  long *v34; // d0 | stack - 0x4d8 | stack - 0x500 | stack - 0x98 | x0 | x19 | x26 | x8
  long v35; // q0 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x90 | x1 | x27
  long *v36; // x22 | x28
  long v37; // d0 | q1 | ram 0x1096f24e0 | stack - 0x518 | stack - 0x580 | x1 | x20 | x8 | x9
  long v38; // d0 | stack - 0x518 | stack - 0x5a0 | stack - 0x90 | x1 | x10 | x20 | x8
  long v39; // d0 | stack - 0x588 | stack - 0x88 | x8
  long v40; // stack - 0x540 | x8
  long v41; // stack - 0x538 | x19 | x8
  unsigned long v42; // d1 | ram 0x1096f24d8 | stack - 0x520
  long v43; // q1 | ram 0x1096f24e0 | stack - 0x518 | x20
  long v44; // stack - 0x510 | x0 | x8
  long v45; // stack - 0x508 | x1
  long v46; // q0 | stack - 0x4f8 | stack - 0x90 | x27
  long v47; // stack - 0x4f0 | stack - 0x88 | x8
  long v48; // stack - 0x4d0 | stack - 0x90 | x8 | x9
  long v49; // d0 | stack - 0x310 | stack - 0x4c0
  long v50; // q0 | stack - 0x308 | stack - 0x4b8
  long v51; // stack - 0x4b0 | x8
  long *v52; // stack - 0x318 | stack - 0x4a0 | x20 | x8
  long v53; // stack - 0x488 | stack - 0x4b0 | x8
  long *v54; // stack - 0x2f8 | stack - 0x480 | x21
  long v55; // d0 | stack - 0x2f0 | stack - 0x478
  long v56; // q0 | stack - 0x2e8 | stack - 0x470
  long v57; // d1 | stack - 0x2e0 | stack - 0x468
  long v58; // q1 | stack - 0x2d8 | stack - 0x460
  unsigned long v59; // d0 | stack - 0x2d0 | stack - 0x458
  unsigned long v60; // q0 | stack - 0x2c8 | stack - 0x450
  unsigned long v61; // d1 | stack - 0x2c0 | stack - 0x448
  unsigned long v62; // q1 | stack - 0x2b8 | stack - 0x440
  char v63 [16]; // q1 | stack - 0x2b0 | stack - 0x438
  char v64 [16]; // q0 | stack - 0x2a0 | stack - 0x428
  unsigned long v65; // d1 | stack - 0x290 | stack - 0x418
  unsigned long v66; // q1 | stack - 0x288 | stack - 0x410
  unsigned long v67; // d0 | stack - 0x280 | stack - 0x408
  unsigned long v68; // q0 | stack - 0x278 | stack - 0x400
  unsigned long v69; // d0 | stack - 0x270 | stack - 0x3f8
  unsigned long v70; // q0 | stack - 0x268 | stack - 0x3f0
  unsigned long v71; // d1 | stack - 0x260 | stack - 0x3e8
  unsigned long v72; // q1 | stack - 0x258 | stack - 0x3e0
  unsigned long v73; // d1 | stack - 0x250 | stack - 0x3d8
  unsigned long v74; // q1 | stack - 0x248 | stack - 0x3d0
  unsigned long v75; // d0 | stack - 0x240 | stack - 0x3c8
  unsigned long v76; // q0 | stack - 0x238 | stack - 0x3c0
  unsigned long v77; // d0 | stack - 0x230 | stack - 0x3b8
  unsigned long v78; // q0 | stack - 0x228 | stack - 0x3b0
  unsigned long v79; // d1 | stack - 0x220 | stack - 0x3a8
  unsigned long v80; // q1 | stack - 0x218 | stack - 0x3a0
  unsigned long v81; // d1 | stack - 0x210 | stack - 0x398
  unsigned long v82; // q1 | stack - 0x208 | stack - 0x390
  unsigned long v83; // d0 | stack - 0x200 | stack - 0x388
  unsigned long v84; // q0 | stack - 0x1f8 | stack - 0x380
  unsigned long v85; // stack - 0x1f0 | stack - 0x378 | x8
  long *v86; // d1 | stack - 0x318 | stack - 0x370
  long v87; // q1 | stack - 0x310 | stack - 0x368
  long v88; // d0 | stack - 0x308 | stack - 0x360
  long v89; // q0 | stack - 0x358
  long *v90; // d0 | d1 | stack - 0x2f8 | stack - 0x350
  long v91; // q0 | q1 | stack - 0x2f0 | stack - 0x348
  long v92; // d1 | d2 | stack - 0x2e8 | stack - 0x340
  long v93; // q1 | q2 | stack - 0x2e0 | stack - 0x338
  long v94; // stack - 0x2d8 | stack - 0x330 | x8 | x9
  long v95; // d0 | q1 | stack - 0x310 | stack - 0x368
  long v96; // d0 | q0 | stack - 0x308 | stack - 0x360
  long v97; // q0 | stack - 0x300 | stack - 0x320 | stack - 0x358 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x22 | x26 | x8 | x9
  long *v98; // d0 | d1 | stack - 0x2f8 | stack - 0x318 | stack - 0x350 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x1 | x10 | x21 | x23 | x27 | x9
  long v99; // d0 | q0 | q1 | stack - 0x2f0 | stack - 0x348
  long v100; // d1 | d2 | q0 | stack - 0x2e8 | stack - 0x340
  long v101; // d1 | q1 | q2 | stack - 0x2e0 | stack - 0x338
  long v102; // q1 | stack - 0x2d8 | stack - 0x330 | x8
  unsigned long v103; // q0 | stack - 0x2c8
  unsigned long v104; // d1 | stack - 0x2c0
  unsigned long v105; // q1 | stack - 0x2b8
  char v106 [16]; // q1 | stack - 0x2b0
  char v107 [16]; // q0 | stack - 0x2a0
  unsigned long v108; // d1 | stack - 0x290
  unsigned long v109; // q1 | stack - 0x288
  unsigned long v110; // d0 | stack - 0x280
  unsigned long v111; // q0 | stack - 0x278
  unsigned long v112; // d0 | stack - 0x270
  unsigned long v113; // q0 | stack - 0x268
  unsigned long v114; // d1 | stack - 0x260
  unsigned long v115; // q1 | stack - 0x258
  unsigned long v116; // d1 | stack - 0x250
  unsigned long v117; // q1 | stack - 0x248
  unsigned long v118; // d0 | stack - 0x240
  unsigned long v119; // q0 | stack - 0x238
  unsigned long v120; // d0 | stack - 0x230
  unsigned long v121; // q0 | stack - 0x228
  unsigned long v122; // d1 | stack - 0x220
  unsigned long v123; // q1 | stack - 0x218
  unsigned long v124; // d1 | stack - 0x210
  unsigned long v125; // q1 | stack - 0x208
  unsigned long v126; // d0 | stack - 0x200
  unsigned long v127; // q0 | stack - 0x1f8
  unsigned long v128; // stack - 0x1f0 | x8
  unsigned int v129; // stack - 0x9c
  long *v130; // d0 | stack - 0x2f8 | stack - 0x318 | stack - 0x4d8 | stack - 0x500 | stack - 0x558 | stack - 0x598 | stack - 0x78 | stack - 0x98 | x0 | x10 | x19 | x23 | x26 | x27 | x9
  long v131; // q0 | stack - 0x4f8 | stack - 0x5a0 | stack - 0x90 | x10 | x27 | x8
  long v132; // stack - 0x588 | stack - 0x88 | x8
  unsigned long *v133; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x578 | stack - 0x80 | stack - 0xa0 | x22 | x24 | x26 | x8 | x9
  long *v134; // stack - 0x2f8 | stack - 0x318 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x10 | x19 | x23 | x27
  
  v96 = 0;
  v95 = 0;
  v13 = (unsigned long *)a1;
  v14 = a2;
  v97 = (unsigned long *)a1;
  v98 = a2;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNvMNtCslNuI3ivjBNK_10acp_client8registryNtB18_13RegistryIndex5parse8RawIndexEB1a_(&v12,&v13);
  v23 = v130;
  v37 = CONCAT44(v129,v12);
  if (v37 == -1) {
    a0->field_0x0 = -0x7ffffffffffffffb;
    *(long **)a0->field_0x8 = v130;
    return;
  }
  v29 = v134;
  v10 = v133;
  v39 = v132;
  v38 = v131;
  v20 = 0;
  v40 = 8;
  v41 = 0;
  v22 = (struct_12 *)(*dat_1099fcff8)();
  if (v22->field_0x10 != '\x01') { // branch-flip
    *(unsigned __int128 *)v8 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v45 = SUB168(*(unsigned __int128 *)v8,8);
    v44 = SUB168(*(unsigned __int128 *)v8,0);
    v22->field_0x8 = v45;
    v22->field_0x10 = 1;
  }
  else {
    v44 = v22->field_0x0;
    v45 = v22->field_0x8;
  }
  v22->field_0x0 = v44 + 1;
  memcpy(&v16,&dat_1096f24c8,0x10);
  v42 = dat_1096f24d8;
  v43 = dat_1096f24e0;
  if (v29) {
    v25 = (long)v29 * 0x10;
    v36 = &v10[3];
    v31 = v10;
    do {
      v25 -= 0x10;
      v32 = &v31[2];
      v3 = (unsigned long *)*v31;
      v30 = (long *)v31[1];
      v95 = 0;
      v96 = 0;
      v13 = v3;
      v14 = v30;
      v97 = v3;
      v98 = v30;
      __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadINtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map8BTreeMapNtNtB1c_6string6StringRNtNtB4_3raw8RawValueEECslNuI3ivjBNK_10acp_client(&v12,&v13);
      if (v12 & 1) { // branch-flip
        v34 = v130;
        if (*v130 != 1) { // branch-flip
          if ((!*v130) && (v130[2]))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130[1],v130[2],1);
        }
        else {
          v27 = v130[1] & 3;
          if (2 <= v27 - 2 && v27) {
            v14 = (long *)(v130[1] - 1);
            v13 = (long)CONCAT71(SUB87(v13,1),3);
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v14);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x28,8);
      }
      else {
        v15 = v130;
        v46 = v131;
        v47 = v132;
        if (v130) {
          v34 = v130;
          v35 = v131;
          while( true ) {
            v5 = ((unsigned short *)v34)[0xe1];
            v33 = v5 * 0x18UL;
            v27 = 0xffffffffffffffff;
            v26 = &v34[0x17];
            v11 = &v34[-1];
            do {
              v28 = v11;
              v4 = v5;
              if (!v33) goto label_103649a60;
              v2 = &v26[3];
              v4 = v26[2];
              v6 = 2 - v4;
              if (3 <= v4 || !v6)
                v4 = 2;
              v21 = memcmp("idNpmDistributionpackageargsenv",(void *)v26[1],v4);
              if (v21)
                v6 = v21;
              v1 = 0 < v6;
              if (v6 <= -1)
                v1 = '\xff';
              v11 = &v28[2];
              v27 += 1;
              v33 -= 0x18;
              v26 = v2;
            } while (v1 == '\x01');
            v4 = v27;
            if (!v1) break;
label_103649a60:
            if (!v35) goto label_103649b98;
            v34 = (long *)v34[v4 + 0x39];
            v35 -= 1;
          }
          v13 = v28[1];
          v14 = (long *)*v11;
          v95 = 0;
          v96 = 0;
          v97 = v13;
          v98 = v14;
          __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCshxvaOLs88l5_5alloc6string6StringECslNuI3ivjBNK_10acp_client(&v12,&v13);
          v34 = v130;
          if (CONCAT44(v129,v12) != -1) { // branch-flip
            v35 = CONCAT44(v129,v12);
            *(unsigned long *)&v9[8] = (unsigned long)v130;
            *(unsigned long *)v9 = v35;
            v48 = v131;
            if ((v131 == 10) && (*(unsigned long *)&s_107eb75ec[0x174] == *v130 && *(unsigned short *)&s_107eb75ec[0x17c] == *(short *)&v130[1])) {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v13,v9);
              if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCslNuI3ivjBNK_10acp_client(v16,&v13) & 1) { // branch-flip
                *&a0->field_0x8 = *(unsigned __int128 *)v9;
                a0->field_0x18 = v48;
                a0->field_0x0 = -0x7ffffffffffffff5;
              }
              else {
                v129 = (unsigned int)((unsigned long)v3 >> 0x20);
                v12 = (unsigned int)v3;
                v131 = 0;
                v132 = 0;
                v130 = v30;
                v133 = v3;
                v134 = v30;
                __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCslNuI3ivjBNK_10acp_client8registry13RegistryAgentEB17_(&v13,&v12);
                v35 = v13;
                if (v13 != (unsigned long *)0xffffffffffffffff) { // branch-flip
                  v26 = v98;
                  v11 = v14;
                  v49 = v95;
                  v50 = v96;
                  v51 = v97;
                  v55 = v99;
                  v56 = v100;
                  v57 = v101;
                  v58 = v102;
                  v65 = v108;
                  v66 = v109;
                  v67 = v110;
                  v68 = v111;
                  v73 = v116;
                  v74 = v117;
                  v75 = v118;
                  v76 = v119;
                  v69 = v112;
                  v70 = v113;
                  v71 = v114;
                  v72 = v115;
                  v85 = v128;
                  v81 = v124;
                  v82 = v125;
                  v83 = v126;
                  v84 = v127;
                  v77 = v120;
                  v78 = v121;
                  v79 = v122;
                  v80 = v123;
                  v59 = v19;
                  v60 = v103;
                  v61 = v104;
                  v62 = v105;
                  memcpy(&v63,&v106,0x10);
                  memcpy(&v64,&v107,0x10);
                  if (*(unsigned long *)v9)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,*(unsigned long *)v9,1);
                  *(unsigned long *)&v7[8] = v50;
                  *(unsigned long *)v7 = v49;
                  v53 = v51;
                  v17 = v35;
                  v52 = v11;
                  v54 = v26;
                  __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry(&v13,&v17);
                  v35 = v13;
                  v90 = v98;
                  v91 = v99;
                  v92 = v100;
                  v93 = v101;
                  v94 = v102;
                  v86 = v14;
                  v87 = v95;
                  v88 = v96;
                  v89 = v97;
                  if (v13 != (unsigned long *)0xffffffffffffffff) {
                    memcpy(v18,&v19,0x118);
                    v33 = v41;
                    if (v41 == v20)
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCslNuI3ivjBNK_10acp_client9allowlist15AgentDefinitionE8grow_oneBQ_(&v20);
                    v34 = (long *)(v40 + v33 * 0x168);
                    *v34 = v35;
                    v34[3] = v88;
                    v34[4] = v89;
                    v34[5] = (long)v90;
                    v34[6] = v91;
                    v34[7] = v92;
                    v34[8] = v93;
                    v34[9] = v94;
                    v34[1] = (long)v86;
                    v34[2] = v87;
                    memcpy(&v34[10],v18,0x118);
                    v41 = v33 + 1;
                    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&v15);
                    goto label_103649d68;
                  }
                  *(long **)a0->field_0x20 = v98;
                  a0->field_0x28 = v99;
                  a0->field_0x30 = v100;
                  a0->field_0x38 = v101;
                  a0->field_0x40 = v102;
                  *(unsigned long *)&v8[8] = (unsigned long)v97;
                  *(unsigned long *)v8 = v96;
                  a0->field_0x0 = (long)v14;
                  *(long *)a0->field_0x8 = v95;
                  *(char (*)[16])&a0->field_0x8[8] = *(unsigned __int128 *)v8;
                }
                else {
                  *&a0->field_0x8 = *(unsigned __int128 *)v9;
                  a0->field_0x0 = -0x7ffffffffffffff8;
                  a0->field_0x18 = v48;
                  *(long **)a0->field_0x20 = v14;
                }
              }
              __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&v15);
              if (v30)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v30,1);
              if (&v10[(long)v29 * 2] != v32) {
                v25 >>= 4;
                do {
                  if (*v36)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36[-1],*v36,1);
                  v36 = &v36[2];
                  v25 -= 1;
                } while (v25);
              }
              if (v39)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v39 << 4,8);
              v24 = *(unsigned long *)&v16[8];
              if (*(unsigned long *)&v16[8]) {
                if (v43) {
                  v36 = (long *)(*(unsigned long *)v16 + 8);
                  v38 = *(long *)*(unsigned long *)v16;
                  v25 = CONCAT17(-(0 <= v38),CONCAT16(-('\0' <= (char)((unsigned long)v38 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v38 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v38 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v38 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v38 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v38 >> 8)),-('\0' <= (char)v38)))))))) & 0x8080808080808080;
                  v29 = (long *)*(unsigned long *)v16;
                  v38 = v43;
                  do {
                    while (!v25) {
                      v30 = &v36[1];
                      v39 = *v36;
                      v29 = &v29[-0x18];
                      v25 = CONCAT17(-(0 <= v39),CONCAT16(-('\0' <= (char)((unsigned long)v39 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v39 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v39 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v39 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v39 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v39 >> 8)),-('\0' <= (char)v39)))))))) & 0x8080808080808080;
                      v36 = v30;
                    }
                    v27 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
                    v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
                    v21 = (unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3;
                    if (v29[-v21 * 3L + -3])
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29[-v21 * 3L + -2],v29[-v21 * 3L + -3],1);
                    v25 = v25 - 1 & v25;
                    v38 -= 1;
                  } while (v38);
                }
                v38 = v24 * 0x19 + 0x21;
                if (v38)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v16 + v24 * -0x18 + -0x18,v38,8);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCslNuI3ivjBNK_10acp_client9allowlist15AgentDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v20);
              if (v20)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v20 * 0x168,8);
              if (!v37)
                return;
              v24 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v37,v24); // return-dupe
              return;
            }
            if (!v35) goto label_103649b98;
            v24 = 1;
          }
          else {
            if (*v130 != 1) { // branch-flip
              if ((!*v130) && (v130[2]))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130[1],v130[2],1);
            }
            else {
              v27 = v130[1] & 3;
              if (2 <= v27 - 2 && v27) {
                v14 = (long *)(v130[1] - 1);
                v13 = (long)CONCAT71(SUB87(v13,1),3);
                __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v14);
              }
            }
            v35 = 0x28;
            v24 = 8;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v35,v24);
        }
label_103649b98:
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&v15);
      }
label_103649d68:
      if (v30)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v30,1);
      v36 = &v36[2];
      v31 = v32;
    } while (v32 != &v10[(long)v29 * 2]);
  }
  if (v39)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v39 << 4,8);
  a0->field_0x20[0] = (char)v20;
  a0->field_0x20[1] = (char)((unsigned long)v20 >> 8);
  a0->field_0x20[2] = (char)((unsigned long)v20 >> 0x10);
  a0->field_0x20[3] = (char)((unsigned long)v20 >> 0x18);
  a0->field_0x20[4] = (char)((unsigned long)v20 >> 0x20);
  a0->field_0x20[5] = (char)((unsigned long)v20 >> 0x28);
  a0->field_0x20[6] = (char)((unsigned long)v20 >> 0x30);
  a0->field_0x20[7] = (char)((unsigned long)v20 >> 0x38);
  a0->field_0x28 = v40;
  a0->field_0x30 = v41;
  *(long **)&a0->field_0x8[8] = v23;
  a0->field_0x18 = v38;
  a0->field_0x0 = -1;
  *(long *)a0->field_0x8 = v37;
  v24 = *(unsigned long *)&v16[8];
  if (!*(unsigned long *)&v16[8])
    return;
  if (v43) {
    v29 = (long *)(*(unsigned long *)v16 + 8);
    v37 = *(long *)*(unsigned long *)v16;
    v25 = CONCAT17(-(0 <= v37),CONCAT16(-('\0' <= (char)((unsigned long)v37 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v37 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v37 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v37 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v37 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v37 >> 8)),-('\0' <= (char)v37)))))))) & 0x8080808080808080;
    v23 = (long *)*(unsigned long *)v16;
    v37 = v43;
    do {
      while (!v25) {
        v36 = &v29[1];
        v38 = *v29;
        v23 = &v23[-0x18];
        v25 = CONCAT17(-(0 <= v38),CONCAT16(-('\0' <= (char)((unsigned long)v38 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v38 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v38 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v38 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v38 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v38 >> 8)),-('\0' <= (char)v38)))))))) & 0x8080808080808080;
        v29 = v36;
      }
      v27 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
      v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
      v21 = (unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3;
      if (v23[-v21 * 3L + -3])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[-v21 * 3L + -2],v23[-v21 * 3L + -3],1);
      v25 = v25 - 1 & v25;
      v37 -= 1;
    } while (v37);
  }
  v37 = v24 * 0x19 + 0x21;
  if (!v37)
    return;
  v23 = (long *)(*(unsigned long *)v16 + v24 * -0x18 + -0x18);
  v24 = 8;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v37,v24);
  return;
}
