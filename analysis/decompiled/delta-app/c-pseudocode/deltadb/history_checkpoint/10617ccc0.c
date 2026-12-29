// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_checkpoint::HistoryCheckpoint>::deserialize_versioned
// Address: 0x10617ccc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_17HistoryCheckpoint21deserialize_versioned(struct_1 *a0,long *a1,unsigned long a2,unsigned long a3,void *a4,unsigned long a5,char **a6) // return-dupe x2
{
  char **v1; // stack - 0x1e8 | stack - 0xa8 | x14 | x9
  unsigned int v2; // stack - 0x94 | stack - 0xb4 | w21 | w9
  unsigned int v3; // tmp
  bool v4; // tmp
  bool v5; // tmp
  bool v6; // w23
  bool v7; // tmp
  char **v8; // stack - 0x188 | stack - 0x200 | stack - 0x94 | stack - 0x98 | stack - 0xb4 | stack - 0xb8 | w13 | w21 | w8 | w9 | x10 | x21 | x24 | x26 | x27 | x28 | x4
  long *v9; // stack - 0x198 | x0 | x10 | x9
  char **v10; // stack - 0x138 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1d8 | x15 | x2 | x21 | x23 | x24 | x8 | x9
  char v11 [17]; // stack - 0x16b
  char v12 [17]; // stack - 0x15a
  char v13 [17]; // stack - 0x149
  char **v14; // d0 | stack - 0x138 | stack - 0x1a8 | stack - 0x98 | stack - 0xb8 | x21 | x24 | x8
  char v15 [17]; // stack - 0x11d
  char v16 [17]; // stack - 0x10c
  char *v17; // stack - 0xc8
  char **v18; // stack - 0x188 | stack - 0x200 | stack - 0xb8 | x10 | x21 | x24 | x26 | x4
  char v19 [17]; // stack - 0xfb
  char v20 [17]; // stack - 0xea
  char v21 [17]; // stack - 0xd9
  bool v22; // tmpzr | w21 | w23 | zr
  void *v23; // stack - 0x130 | stack - 0x180 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1c8 | stack - 0x1e0 | stack - 0x208 | stack - 0xb0 | x0 | x1 | x12 | x15 | x16 | x20 | x23 | x24 | x25 | x27 | x3 | x8
  void *v24; // stack - 0x130 | stack - 0x1c8 | x1 | x20 | x23 | x25
  char **v25; // stack - 0x188 | stack - 0x200 | stack - 0xb8 | x10 | x21 | x23 | x24 | x26 | x28 | x4
  long *v26; // stack - 0x198 | x9
  char **v27; // stack - 0x138 | stack - 0x1d8 | x2 | x21 | x26 | x9
  void *v28; // x11
  void *v29; // q0 | stack - 0x130 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x90 | stack - 0xb0 | x0 | x1 | x11 | x12 | x20 | x23 | x25 | x27
  void *v30; // x12
  void *v31; // x12
  void *v32; // x12
  void *v33; // x12
  void *v34; // x12
  unsigned int v35; // w13
  unsigned int v36; // w13
  unsigned int v37; // w13
  unsigned int v38; // stack - 0x1e0 | stack - 0xb4 | w13 | w8
  unsigned int v39; // w13
  char **v40; // x14
  char **v41; // x14
  char **v42; // x14
  char **v43; // stack - 0x1e8 | stack - 0xa8 | stack - 0xb8 | x13 | x14 | x26
  char **v44; // x14
  char **v45; // x14
  char **v46; // x17
  char **v47; // x17
  char **v48; // x17
  char **v49; // stack - 0x210 | stack - 0xa8 | stack - 0xb8 | x17 | x28
  char **v50; // x17
  char **v51; // x17
  char **v52; // x17
  void *v53; // stack - 0x128 | stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | x1 | x11 | x16 | x20 | x24 | x8
  int v54; // w21
  void *v55; // stack - 0x1e0 | stack - 0x1f8 | stack - 0xb0 | x0 | x10 | x21 | x3
  void *v56; // stack - 0x128 | x22 | x23
  void *v57; // stack - 0x128 | x22 | x23
  bool v58; // w23 | w24 | w28
  char **v59; // stack - 0x178 | stack - 0x188 | stack - 0x1f0 | stack - 0x200 | stack - 0xa8 | stack - 0xb8 | x10 | x21 | x24 | x26 | x28 | x4 | x5
  void *v60; // stack - 0x128 | stack - 0x88 | x11 | x25
  char **v61; // stack - 0xb8 | x14 | x26 | x27
  char **v62; // stack - 0x210 | stack - 0xa8 | stack - 0xb8 | x16 | x17 | x27
  char **v63; // stack - 0x178 | stack - 0x188 | stack - 0x1f0 | stack - 0x200 | stack - 0xa8 | stack - 0xb8 | x10 | x21 | x24 | x26 | x28 | x3 | x4 | x5
  unsigned __int128 v64; // x1:x0
  void *v65; // stack - 0x180 | stack - 0x208 | stack - 0xb0 | x0
  void *v66; // stack - 0x180 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x208 | stack - 0xb0 | x0 | x12 | x27 | x3 | x8
  void *v67; // stack - 0x1d0 | stack - 0xb0 | x0 | x12 | x23 | x27
  void *v68; // stack - 0x130 | stack - 0x1c8 | x1 | x20 | x23 | x25
  void *v69; // q0 | stack - 0x130 | stack - 0x1c0 | stack - 0x90 | x11 | x20 | x8
  void *v70; // stack - 0x1b8 | stack - 0xb0 | x15 | x27 | x8
  void *v71; // stack - 0x130 | stack - 0x1b0 | x16 | x20 | x24 | x8
  char **v72; // d0 | stack - 0x138 | stack - 0x1a8 | stack - 0x98 | stack - 0xa8 | x0 | x21 | x24 | x27 | x8
  char **v73; // stack - 0x138 | stack - 0x1a0 | x15 | x23 | x24 | x8
  unsigned long v74; // stack - 0x190 | x1 | x8
  void *v75; // stack - 0x180 | stack - 0x208 | stack - 0xb0 | x0
  char **v76; // stack - 0x178 | stack - 0x1f0 | stack - 0xa8 | x24 | x28 | x5
  void *v77; // stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | x1 | x11 | x16 | x20 | x24 | x8
  void *v78; // stack - 0x128 | stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | x1 | x11 | x16 | x20 | x22 | x23 | x24 | x25 | x8
  unsigned long v79; // stack - 0xc0
  void *v80; // stack - 0x180 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x208 | stack - 0xb0 | x0 | x10 | x12 | x27 | x3 | x8
  char **v81; // stack - 0x178 | stack - 0x1a8 | stack - 0x1f0 | stack - 0xa8 | x0 | x14 | x17 | x24 | x27 | x28 | x5
  void *v82; // stack - 0x130 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0xa0 | x1 | x11 | x16 | x20 | x24 | x8
  void *v83; // q0 | stack - 0x130 | stack - 0x1c0 | stack - 0x90 | stack - 0xb0 | x10 | x11 | x20
  unsigned long v84; // stack - 0x88
  void *v85; // stack - 0x80
  
  v9 = a1;
  v74 = a2;
  if (!a2) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v14);
    v23 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb((char *)0x1092163e0,0x1b,&v14);
    goto label_10617cff4;
  }
  if (*(char *)a1 == 'D') {
    if (8 <= a2) {
      if (*a1 != 0x54504b4341544c44) {
        v23 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb((char *)0x1092163fb,0x2c);
        goto label_10617cff4;
      }
      v74 = a2 - 0xc;
      if (0xc <= a2) {
        v2 = *(unsigned int *)&a1[1];
        v9 = (long *)((long)a1 + 0xc);
        v3 = (v2 & 0xff00ff00) >> 8 | (v2 & 0xff00ff) << 8;
        v8 = (char **)CONCAT44(((unsigned int *)&v8)[1],v3 >> 0x10 | v3 << 0x10);
        if (v2 != 0x1000000) {
          v14 = (char **)&v8;
          v83 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v84 = 0x107dc86c0;
          v85 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v23 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109439f82,&v14);
          goto label_10617cff4;
        }
        goto label_10617cd44;
      }
    }
    v74 = a2;
    v23 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(0x109947bd0);
label_10617cff4:
    a0->field_0x0 = (char **)0xffffffffffffffff;
    a0->field_0x8 = v23;
    return;
  }
label_10617cd44:
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v8,&v9);
  v2 = ((unsigned int *)&v8)[1];
  if ((char)v8 != '\xff') {
    v14 = v8;
    v83 = v80;
    v72 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v14);
    goto label_10617d704;
  }
  v18 = (char **)0xffffffffffffffff;
  if (((unsigned int *)&v8)[1]) { // branch-flip
    v11[0] = 0;
    v64 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointRegisterENtB6_9Versioned16decode_versionedRShEB15_(&v10,&v9,v11);
    v23 = v77;
    v73 = v10;
    v65 = SUB168(v64,0);
    if (v10 != (char **)0xffffffffffffffff) {
      v56 = v78;
      if (v2 == 1) {
        v22 = 0;
        v25 = (char **)0xffffffffffffffff;
        v72 = (char **)0xffffffffffffffff;
        v61 = (char **)0xffffffffffffffff;
        v62 = (char **)0xffffffffffffffff;
        v63 = (char **)0xffffffffffffffff;
        v24 = SUB168(v64,8);
        v27 = (char **)0xffffffffffffffff;
        v29 = v28;
        v67 = v30;
        v43 = v40;
        v49 = v46;
        v38 = v35;
label_10617ce5c:
        if (v72 != (char **)0xffffffffffffffff) { // branch-flip
          v14 = v72;
          v83 = v29;
          if (v27 != (char **)0xffffffffffffffff) {
            if (v25 != (char **)0xffffffffffffffff) {
              if (!v22)
                v38 = 0;
              v22 = v61 != (char **)0xffffffffffffffff;
              a0->field_0x18 = v72;
              a0->field_0x20 = v29;
              v1 = NULL;
              if (v22)
                v1 = v43;
              v29 = (void *)0x8;
              if (v22)
                v29 = v67;
              v43 = NULL;
              if (v22)
                v43 = v61;
              v22 = v62 != (char **)0xffffffffffffffff;
              v61 = NULL;
              if (v22)
                v61 = v62;
              a0->field_0x0 = v73;
              a0->field_0x8 = v23;
              v23 = (void *)0x8;
              if (v22)
                v23 = v70;
              v62 = NULL;
              if (v22)
                v62 = v49;
              a0->field_0x10 = v56;
              v22 = v63 != (char **)0xffffffffffffffff;
              v49 = NULL;
              if (v22)
                v49 = v63;
              v55 = (void *)0x8;
              if (v22)
                v55 = a4;
              v63 = NULL;
              if (v22)
                v63 = v59;
              a0->field_0x28 = v60;
              a0->field_0x30 = v27;
              a0->field_0x38 = v24;
              a0->field_0x40 = v53;
              a0->field_0x48 = v25;
              a0->field_0x50 = v65;
              a0->field_0x58 = a6;
              a0->field_0x60 = v43;
              a0->field_0x68 = v29;
              a0->field_0x70 = v1;
              a0->field_0x78 = v61;
              a0->field_0x80 = v23;
              a0->field_0x88 = v62;
              a0->field_0x90 = v49;
              a0->field_0x98 = v55;
              a0->field_0xa0 = v63;
              a0->field_0xa8 = v38;
              return;
            }
            v72 = (void *)__RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0Bb_();
            if (v53) {
              v29 = v24;
              do {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(v29);
                v29 = &v29[0xe0];
                v53 = &v53[-1];
              } while (v53);
            }
            if (v27) { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,(long)v27 * 0xe0,8);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v14);
            }
            else {
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v14);
            }
            if (v14)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,(long)v14 << 7,8);
            if (v56) {
              v29 = &v23[0x58];
              do {
                (**(void **)(*(long *)&v29[-0x18] + 0x20))(*(unsigned long *)v29,*(unsigned long *)&v29[-0x10],*(unsigned long *)&v29[-8]);
                v29 = &v29[0x60];
                v56 = &v56[-1];
              } while (v56);
            }
            if (v73)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)v73 * 0x60,8);
            if (1 <= (long)v63)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,(long)v63 * 0x38,8);
            if (1 <= (long)v62)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v62 * 0x38,8);
            if (1 <= (long)v61)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,(long)v61 << 5,8);
            goto label_10617d704;
          }
          v66 = (void *)__RNCINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsa_0Bb_();
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v14);
          if (v72)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,(long)v72 << 7,8);
          if (v56) {
            v55 = &v23[0x58];
            v57 = v56;
            do {
              (**(void **)(*(long *)&v55[-0x18] + 0x20))(*(unsigned long *)v55,*(unsigned long *)&v55[-0x10],*(unsigned long *)&v55[-8]);
              v55 = &v55[0x60];
              v57 = &v57[-1];
            } while (v57);
          }
          if (v73) // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)v73 * 0x60,8);
          else {
            v73 = NULL;
          }
          v58 = 0;
          v27 = (char **)0xffffffffffffffff;
        }
        else {
          v66 = (void *)__RNCINvXs2i_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsf_0Bb_();
          if (v56) {
            v55 = &v23[0x58];
            v57 = v56;
            do {
              (**(void **)(*(long *)&v55[-0x18] + 0x20))(*(unsigned long *)v55,*(unsigned long *)&v55[-0x10],*(unsigned long *)&v55[-8]);
              v55 = &v55[0x60];
              v57 = &v57[-1];
            } while (v57);
          }
          if (v73) // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)v73 * 0x60,8);
          else {
            v73 = NULL;
          }
          v58 = 1;
          v72 = (char **)0xffffffffffffffff;
        }
        v4 = 0;
        v5 = 0;
        v22 = 0;
        v55 = v66;
        v69 = v29;
        v68 = v24;
label_10617d93c:
        v71 = v23;
        if (1 <= (long)v63) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,(long)v63 * 0x38,8);
          v66 = v55;
          v4 = v5;
        }
        goto label_10617d300;
      }
      v71 = v77;
      v12[0] = 0;
      v64 = __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointMapEntryENtB6_9Versioned16decode_versionedRShEB15_(&v10,&v9,v12);
      v29 = v77;
      v72 = v10;
      v24 = SUB168(v64,8);
      v65 = SUB168(v64,0);
      if (v10 == (char **)0xffffffffffffffff) {
        v17 = "deltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
        v79 = 0x2e;
        v14 = &v17;
        v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x109430929,&v14);
        v82 = v77;
        v14 = (char **)0xffffffffffffffff;
        v80 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,&v14);
        v10 = (char **)0xffffffffffffffff;
        v72 = (char **)0xffffffffffffffff;
        v78 = v77;
        goto label_10617d608;
      }
      v60 = v78;
      if (v2 < 3) {
        v22 = 0;
        v25 = (char **)0xffffffffffffffff;
        v27 = (char **)0xffffffffffffffff;
        v61 = (char **)0xffffffffffffffff;
        v62 = (char **)0xffffffffffffffff;
        v63 = (char **)0xffffffffffffffff;
        v67 = v31;
        v43 = v41;
        v49 = v47;
        v38 = v36;
        goto label_10617ce5c;
      }
      v69 = v77;
      v13[0] = 0;
      v65 = (void *)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint33HistoryCheckpointScratchBufferRefENtB6_9Versioned16decode_versionedRShEB15_(&v10,&v9,v13);
      if (v10 == (char **)0xffffffffffffffff) {
        v17 = "deltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
        v79 = 0x2e;
        v14 = &v17;
        v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x109430141,&v14);
        v82 = v77;
        v14 = (char **)0xffffffffffffffff;
        v80 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,&v14);
        v10 = (char **)0xffffffffffffffff;
        v78 = v77;
        goto label_10617d608;
      }
      v24 = v77;
      v27 = v10;
      v53 = v78;
      if (v2 == 3) {
        v22 = 0;
        v25 = (char **)0xffffffffffffffff;
        v61 = (char **)0xffffffffffffffff;
        v62 = (char **)0xffffffffffffffff;
        v63 = (char **)0xffffffffffffffff;
        v67 = v32;
        v43 = v42;
        v49 = v48;
        v38 = v37;
        goto label_10617ce5c;
      }
      v68 = v77;
      v15[0] = 0;
      __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointWorktreeENtB6_9Versioned16decode_versionedRShEB15_(&v14,&v9,v15);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointWorktreeENtB5_5ErrorEINtB5_7ContextB1a_B2T_E12with_contextNtNtB1f_6string6StringNCINvXs2i_B1J_NtB1J_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEs5_0EB1L_(&v8,&v14);
      v65 = v80;
      v25 = v8;
      if (v8 == (char **)0xffffffffffffffff) goto label_10617d608;
      a6 = v81;
      v76 = v81;
      v18 = v8;
      v75 = v80;
      v67 = v33;
      v43 = v44;
      v49 = v50;
      v38 = v39;
      if (v2 < 5) {
        v22 = 0;
        v61 = (char **)0xffffffffffffffff;
        v62 = (char **)0xffffffffffffffff;
        v63 = (char **)0xffffffffffffffff;
        v18 = v8;
        v75 = v80;
        goto label_10617ce5c;
      }
      if (v74) { // branch-flip
        v26 = (long *)((long)v9 + 1);
        v22 = *(char *)v9 != '\xc0';
        if (!v22) {
          v74 -= 1;
          v9 = v26;
label_10617d3ec:
          if (v2 == 5) {
            v61 = (char **)0xffffffffffffffff;
            v62 = (char **)0xffffffffffffffff;
label_10617d7b4:
            v63 = (char **)0xffffffffffffffff;
            goto label_10617ce5c;
          }
          if (!v74) goto label_10617d944;
          v26 = (long *)((long)v9 + 1);
          if (*(char *)v9 != '\xc0') { // branch-flip
            v19[0] = 0;
            __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history5MapIdENtB6_9Versioned16decode_versionedRShEB15_(&v14,&v9,v19);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history5MapIdENtB5_5ErrorEINtB5_7ContextB1a_B2m_E12with_contextNtNtB1f_6string6StringNCINvXs2i_NtB1L_18history_checkpointNtB3F_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3F_23CheckpointHashingReaderEEs9_0EB1L_(&v8,&v14);
            if (v8 == (char **)0xffffffffffffffff) {
              v22 = 1;
              v58 = 1;
              v4 = 1;
              v66 = v80;
              goto label_10617d394;
            }
            v67 = v80;
            v43 = v81;
            v49 = v52;
            v59 = a6;
            v61 = v8;
          }
          else {
            v74 -= 1;
            v61 = (char **)0xffffffffffffffff;
            v9 = v26;
          }
          if (v2 < 7) {
            v62 = (char **)0xffffffffffffffff;
            goto label_10617d7b4;
          }
          if (v74) { // branch-flip
            v26 = (long *)((long)v9 + 1);
            if (*(char *)v9 != '\xc0') { // branch-flip
              v20[0] = 0;
              __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint34HistoryCheckpointRegisterObjectRefENtB6_9Versioned16decode_versionedRShEB15_(&v14,&v9,v20);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint34HistoryCheckpointRegisterObjectRefENtB5_5ErrorEINtB5_7ContextB1a_B32_E12with_contextNtNtB1f_6string6StringNCINvXs2i_B1J_NtB1J_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEsb_0EB1L_(&v8,&v14);
              v70 = v80;
              if (v8 == (char **)0xffffffffffffffff) goto label_10617d9e8;
              v49 = v81;
              v59 = v25;
              v62 = v8;
            }
            else {
              v74 -= 1;
              v62 = (char **)0xffffffffffffffff;
              v9 = v26;
            }
            if (v2 == 7) goto label_10617d7b4;
            if (v74) {
              v26 = (long *)((long)v9 + 1);
              if (*(char *)v9 != '\xc0') { // branch-flip
                v21[0] = 0;
                __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint29HistoryCheckpointMapObjectRefENtB6_9Versioned16decode_versionedRShEB15_(&v14,&v9,v21);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint29HistoryCheckpointMapObjectRefENtB5_5ErrorEINtB5_7ContextB1a_B2X_E12with_contextNtNtB1f_6string6StringNCINvXs2i_B1J_NtB1J_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEsd_0EB1L_(&v8,&v14);
                if (v8 == (char **)0xffffffffffffffff) goto label_10617d9b4;
                a4 = v80;
                v59 = v81;
                v63 = v8;
              }
              else {
                v74 -= 1;
                v63 = (char **)0xffffffffffffffff;
                v9 = v26;
              }
              if (9 <= v2) { // branch-flip
                v54 = v2 - 8;
                do {
                  v66 = (void *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(&v9);
                  if (v66) {
                    v5 = 1;
                    v4 = 1;
                    v58 = 1;
                    v22 = 1;
                    v55 = v66;
                    v69 = v29;
                    v68 = v77;
                    goto label_10617d93c;
                  }
                  v54 -= 1;
                } while (v54);
              }
              else {
              }
              goto label_10617ce5c;
            }
            v80 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_10617d9b4:
            if (1 <= (long)v62)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v62 * 0x38,8);
          }
          else {
            v80 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
          }
label_10617d9e8:
          v4 = 1;
          v22 = 1;
          v58 = 1;
          v66 = v80;
          v5 = 1;
          v6 = v4;
          v7 = 1;
          if (v61 == (char **)0xffffffffffffffff) goto label_10617d394;
          goto label_10617d35c;
        }
        v16[0] = 0;
        __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v14,&v9,v16);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultmNtB5_5ErrorEINtB5_7ContextmB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2i_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB2H_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB2H_23CheckpointHashingReaderEEs7_0EB2J_(&v8,&v14);
        if ((int)v8 != 1) {
          v67 = v34;
          v43 = v45;
          v49 = v51;
          v59 = a6;
          v38 = ((unsigned int *)&v8)[1];
          goto label_10617d3ec;
        }
        v4 = 1;
        v22 = 1;
        v58 = 1;
        v66 = v80;
      }
      else {
label_10617d944:
        v66 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
        v4 = 1;
        v22 = 1;
        v58 = 1;
      }
      goto label_10617d394;
    }
    v17 = "deltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
    v79 = 0x2e;
    v14 = &v17;
    v83 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x1094309e5,&v14);
    v82 = v77;
    v14 = (char **)0xffffffffffffffff;
    v80 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,&v14);
    v10 = (char **)0xffffffffffffffff;
    v72 = (char **)0xffffffffffffffff;
    v78 = v77;
label_10617d608:
    v22 = 1;
    v4 = 1;
    v27 = v10;
    v53 = v78;
    v66 = v80;
label_10617d614:
    if (v27 != (char **)0xffffffffffffffff) {
      if (v53) {
        v23 = v68;
        do {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(v23);
          v23 = &v23[0xe0];
          v53 = &v53[-1];
        } while (v53);
      }
      if (v27)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,(long)v27 * 0xe0,8);
    }
    v23 = v66;
    if (v22) {
label_10617d660:
      v23 = v66;
      if (v72 != (char **)0xffffffffffffffff) {
        if (v60) {
          v23 = &v69[0x78];
          do {
            (**(void **)(*(long *)&v23[-0x38] + 0x20))(*(unsigned long *)&v23[-0x20],*(unsigned long *)&v23[-0x30],*(unsigned long *)&v23[-0x28]);
            (**(void **)(*(long *)&v23[-0x18] + 0x20))(*(unsigned long *)v23,*(unsigned long *)&v23[-0x10],*(unsigned long *)&v23[-8]);
            v23 = &v23[0x80];
            v60 = &v60[-1];
          } while (v60);
        }
        v23 = v66;
        if (v72) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,(long)v72 << 7,8);
          v23 = v66;
        }
      }
    }
  }
  else {
    v58 = 1;
    v66 = (void *)__RNCINvXs2i_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_17HistoryCheckpointNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEse_0Bb_();
    v4 = 0;
    v62 = (char **)0xffffffffffffffff;
    v61 = (char **)0xffffffffffffffff;
    v27 = (char **)0xffffffffffffffff;
    v72 = (char **)0xffffffffffffffff;
    v73 = (char **)0xffffffffffffffff;
    v25 = (char **)0xffffffffffffffff;
    v22 = 1;
label_10617d300:
    if (1 <= (long)v62)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v62 * 0x38,8);
    v5 = v22;
    v6 = v58;
    v7 = v4;
    if (v61 != (char **)0xffffffffffffffff) {
label_10617d35c:
      v4 = v7;
      v58 = v6;
      v22 = v5;
      if (v61)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,(long)v61 << 5,8);
    }
    if (v25 != (char **)0xffffffffffffffff) { // branch-flip
label_10617d394:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint25HistoryCheckpointWorktreeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v18);
      if (!v25) goto label_10617d3ac;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,(long)v25 * 0x198,8);
      if (v58) goto label_10617d614;
    }
    else {
label_10617d3ac:
      if (v58) goto label_10617d614;
    }
    v23 = v66;
    if (v22) goto label_10617d660;
  }
  v72 = (char **)v23;
  if ((v4) && (v73 != (char **)0xffffffffffffffff)) {
    if (v56) {
      v23 = &v71[0x58];
      do {
        (**(void **)(*(long *)&v23[-0x18] + 0x20))(*(unsigned long *)v23,*(unsigned long *)&v23[-0x10],*(unsigned long *)&v23[-8]);
        v23 = &v23[0x60];
        v56 = &v56[-1];
      } while (v56);
    }
    if (v73)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,(long)v73 * 0x60,8);
  }
label_10617d704:
  v8 = (char **)0x109216427;
  v80 = (void *)0x2b;
  v14 = (char **)0xffffffffffffffff;
  v81 = v72;
  v23 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v8,&v14);
  a0->field_0x0 = (char **)0xffffffffffffffff;
  a0->field_0x8 = v23;
  return;
}
