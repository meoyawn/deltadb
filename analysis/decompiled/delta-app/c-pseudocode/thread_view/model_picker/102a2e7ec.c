// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::model_picker::ModelPicker>::preference_selector
// Address: 0x102a2e7ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8IpwkmZUuEM_11thread_view12model_pickerNtB2_11ModelPicker19preference_selector(unsigned long a0,struct_16 *a1,char (*a2)[16],char a3,unsigned long *a4,unsigned long *a5,unsigned long a6,unsigned long a7)
{
  unsigned long *v1; // stack - 0x340 | x21
  char v2 [1328]; // stack - 0x958
  char v3 [8]; // stack - 0x11c0
  unsigned long v4; // d0 | stack - 0x1a28
  long *v5; // q0 | stack - 0x1a20 | stack - 0xc08 | x8
  long v6; // d0 | stack - 0xf0
  long v7; // d0 | stack - 0xa78 | stack - 0xf0 | x8
  long *v8; // q0 | stack - 0xa70 | stack - 0xe8 | w8 | x8
  long *v9; // d1 | stack - 0xa68 | stack - 0xe0 | x8
  char v10 [16]; // d0 | q0 | stack - 0x90
  long v11; // tmp_ldxn | x8
  char (*v12)[16]; // stack - 0x348 | x0 | x1 | x26 | x27 | x28
  char (*v13)[16]; // stack - 0x348 | x27
  unsigned long v14; // d1 | q0
  struct_16 v15; // q1
  unsigned long v16; // d1 | q1
  unsigned long v17; // q1
  long *v18; // q0 | stack - 0x1a20
  unsigned long v19; // stack - 0x1a18 | x8
  char v20; // stack - 0x11b8
  char *v21; // stack - 0x11b0
  unsigned long v22; // stack - 0x11a8
  char (*v23)[16]; // stack - 0x1198 | x0 | x26
  unsigned long v24; // stack - 0x1190
  unsigned long *v25; // stack - 0x1188 | x0
  unsigned long v26; // stack - 0x1180
  unsigned long v27; // stack - 0x1178
  unsigned long v28; // stack - 0x1170
  unsigned int v29; // stack - 0x1160
  unsigned long v30; // d0 | ram 0x107397d08 | stack - 0x115c
  unsigned short v31; // stack - 0x1154
  char v32; // stack - 0x1152
  unsigned long v33; // stack - 0x1060
  unsigned long v34; // d0 | stack - 0x1a28 | stack - 0xc10 | w8
  unsigned long v35; // stack - 0x1a18 | stack - 0xc00 | x8
  unsigned long v36; // q1 | stack - 0xa60 | stack - 0xd8
  unsigned long v37; // d0 | stack - 0xa58
  unsigned long v38; // q0 | stack - 0xa50 | stack - 0xc8
  unsigned long v39; // d1 | stack - 0xa48 | stack - 0xc0
  unsigned long v40; // q1 | stack - 0xa40 | stack - 0xb8
  unsigned long v41; // d0 | stack - 0xa38 | stack - 0xb0
  unsigned long v42; // q0 | stack - 0xa30
  unsigned long v43; // d1 | stack - 0xa0 | stack - 0xa28
  unsigned long v44; // q1 | stack - 0x98 | stack - 0xa20
  unsigned long v45; // stack - 0x428
  unsigned long v46; // stack - 0x418
  unsigned long v47; // stack - 0x410
  unsigned long v48; // stack - 0x408
  unsigned int v49; // stack - 0x400
  unsigned int v50; // stack - 0x3f8
  char v51; // stack - 0x3d8
  char v52; // stack - 0x3d0
  char v53; // stack - 0x3c8
  char *v54; // stack - 0x3c0
  unsigned long v55; // stack - 0x3b8
  char v56; // stack - 0x3a8
  char v57; // stack - 0x390
  char v58; // stack - 0x378
  char v59; // stack - 0x360
  char (*v60)[16]; // stack - 0x348 | x0 | x27 | x28
  unsigned long *v61; // stack - 0x340 | x21
  unsigned long v62; // stack - 0x338
  unsigned long v63; // stack - 0x328
  unsigned long v64; // stack - 0x318
  unsigned long v65; // stack - 0x308
  unsigned long v66; // stack - 0x300
  unsigned long v67; // stack - 0x2f8
  unsigned long v68; // stack - 0x2f0
  unsigned long v69; // stack - 0x2e8
  unsigned long v70; // stack - 0x2e0
  unsigned long v71; // stack - 0x2d8
  unsigned int v72; // stack - 0x2d0
  unsigned int v73; // stack - 0x2bc
  unsigned int v74; // stack - 0x2a8
  char v75; // stack - 0x2a4
  char v76; // stack - 0x290
  unsigned long v77; // d0 | ram 0x106fee0c0 | stack - 0x27c
  unsigned long v78; // stack - 0x270
  unsigned long v79; // stack - 0x210
  unsigned int v80; // stack - 0x1b0
  unsigned int v81; // stack - 0x1a8
  unsigned int v82; // stack - 0x158
  unsigned long v83; // d0 | stack - 0x150 | stack - 0x90
  unsigned long v84; // q0 | stack - 0x148 | stack - 0x88
  long v85; // stack - 0x140 | stack - 0x80 | x8
  unsigned int v86; // stack - 0x120
  unsigned int v87; // stack - 0x10c
  unsigned short v88; // stack - 0xf7
  long *v89; // q0 | stack - 0xe8
  long *v90; // d1 | stack - 0xe0
  unsigned long v91; // q1 | stack - 0xd8
  unsigned int v92; // stack - 0xd0
  unsigned int v93; // stack - 0xcc
  unsigned long v94; // q0 | stack - 0xc8
  unsigned long v95; // d1 | stack - 0xc0
  unsigned long v96; // q1 | stack - 0xb8
  unsigned long v97; // d0 | stack - 0xb0
  unsigned int v98; // stack - 0xa8
  unsigned int v99; // stack - 0xa4
  unsigned long v100; // d1 | stack - 0xa0
  unsigned long v101; // q1 | stack - 0x98
  long v102; // stack - 0x80 | x8
  
  v33 = 0;
  v13 = (char (*)[16])v2;
  if ((*a2)[0] == '\x19') goto label_102a2ec90;
  *(unsigned __int128 *)v10 = *a2;
  v102 = *(long *)a2[1];
  v12 = v13;
  while( true ) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui8elements3div3div(v2,s_10963c700);
    v52 = 2;
    v53 = 0x18;
    v54 = "model-preference-triggerModelcalled `Result::unwrap()` on an `Err` value";
    v55 = 0x18;
    v75 = 5;
    v76 = 0xff;
    v72 = 0;
    v73 = 0;
    v49 = 0xffffffff;
    v50 = 0xffffffff;
    v45 = 0;
    v74 = 0x1010101;
    v56 = 0xff;
    v57 = 0xff;
    v58 = 0xff;
    v59 = 0xff;
    v60 = NULL;
    v62 = 0;
    v77 = dat_106fee0c0;
    v63 = 0;
    v64 = 0;
    v46 = 0;
    v47 = 8;
    v48 = 0;
    v65 = 0;
    v66 = 0;
    v67 = 0;
    v68 = 0;
    v69 = 0;
    v70 = 0;
    v71 = 0;
    v51 = 2;
    v83 = *(unsigned long *)v10;
    v84 = *(unsigned long *)&v10[8];
    v85 = v102;
    v86 = 0xffffffff;
    v82 = 0xffffffff;
    v12[0x82][0] = 0xff;
    v87 = 0xffffffff;
    v78 = 0xffffffffffffffff;
    v79 = 0xffffffffffffffff;
    v81 = 0xffffffff;
    v12[0x86][0] = 1;
    v80 = 0;
    v88 = 0;
    memcpy(v3,v2,0x6e8);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v4,"Modelcalled `Result::unwrap()` on an `Err` value",5);
    if (((unsigned char)v34 != 0xff) && (0x19 <= (unsigned char)v34)) {
      v11 = *v5;
      *v5 = v11 + -1;
      LORelease();
      if (v11 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v5);
      }
    }
    v34 = v4;
    v5 = v18;
    v35 = v19;
    memcpy(v2,v3,0x6e8);
    v1 = v61;
    v13 = v60;
    v12[0x6b][4] = 2;
    v12[0x6e][0] = 1;
    v12[0x6d][0xc] = a3;
    v12[0x86][1] = 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    if (v12) { // branch-flip
      *v12 = *a2;
      *(long *)v12[1] = *(long *)a2[1];
      if (v13) {
        if ((void *)*v1)
          (*(void *)*v1)(v13);
        if (v1[1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v1[1],v1[2]);
      }
      v60 = v12;
      v61 = (unsigned long *)0x109657870;
      memcpy(v3,v2,0x868);
      __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(&v6,0x3b);
      v98 = 0x3f400000;
      v92 = 0xe;
      if (v7 != -1) {
        if ((v7) && (v7 == 1)) {
          v11 = *v8;
          *v8 = v11 + -1;
          LORelease();
          if (v11 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs82bWklYMk3w_3std4path4PathE9drop_slowCs4Xl2xw3ZkfK_11zeta_prompt(&v8);
          }
        }
        else if (0x19 <= (unsigned char)v8) {
          v11 = *v9;
          *v9 = v11 + -1;
          LORelease();
          if (v11 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v9);
          }
        }
      }
      v37 = CONCAT44(v93,v92);
      v38 = v94;
      v39 = v95;
      v40 = v96;
      v42 = CONCAT44(v99,v98);
      v41 = v97;
      v43 = v100;
      v44 = v101;
      v7 = v6;
      v8 = v89;
      v9 = v90;
      v36 = v91;
      memcpy(&v4,v3,0x868);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x878,8);
      v12 = (char (*)[16])&v7;
      if (!a2) goto label_102a2ec78;
      memcpy(a2,&v4,0x868);
      ((long *)a2[0x86])[1] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8);
      if (v25) {
        v14 = *a4;
        v16 = a4[1];
        *v25 = 1;
        v25[1] = 1;
        v25[2] = v14;
        v25[3] = v16;
        v14 = a5[1];
        v16 = a5[2];
        v17 = a5[3];
        v25[7] = *a5;
        v25[8] = v14;
        v25[9] = v16;
        v25[10] = v17;
        v14 = a1->field_0x8;
        v15 = a1[1];
        v25[0xb] = a1->field_0x0;
        v25[0xc] = v14;
        v25[4] = a4[2];
        v25[5] = a6;
        v25[6] = a7;
        *(struct_16 *)&v25[0xd] = v15;
        *(char *)&v25[0xf] = a3;
        v3[0] = 2;
        v20 = 0x18;
        v21 = "model-preference-pickermodel-preference-triggerModelcalled `Result::unwrap()` on an `Err` value";
        v22 = 0x17;
        v23 = a2;
        v24 = 0x109653f60;
        v26 = 0x109653f00;
        v28 = 0;
        v27 = 0;
        v29 = 1;
        v30 = dat_107397d08;
        v31 = 0x100;
        v32 = 0xff;
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newINtNtNtCsEUXNfmgVVH_2ui10components12popover_menu11PopoverMenuNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEB1Y_(a0,v3);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      v12 = a2;
label_102a2ec78:
      a2 = v12;
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x878);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
label_102a2ec90:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v10,a2);
    v12 = v13;
  }
}
