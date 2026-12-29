// Generated c pseudocode; not original source.
// Address: 0x106f379c0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtCshvfOvuTnwyl_21delta_remote_protocol13ClientMessageNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCselsIFnXOfRf_12delta_remote(char (*a0)[16],undefined16 a1,char a2[16],char a3[16],unsigned char ****a4) // return-dupe x6
{
  char v1 [16]; // q0 | ram 0x10911f62b | ram 0x10911f62c | ram 0x10911f62d | ram 0x10911f62e | ram 0x10911f62f | ram 0x10911f630 | ram 0x10911f631 | ram 0x10911f632 | ram 0x10911f633 | ram 0x10911f634 | ram 0x10911f635 | ram 0x10911f636 | ram 0x10911f637 | ram 0x10911f638 | ram 0x10911f639 | ram 0x10911f63a
  char v2 [16]; // q0 | q1 | ram 0x1091d8781 | ram 0x1091d8782 | ram 0x1091d8783 | ram 0x1091d8784 | ram 0x1091d8785 | ram 0x1091d8786 | ram 0x1091d8787 | ram 0x1091d8788 | ram 0x1091d8789 | ram 0x1091d878a | ram 0x1091d878b | ram 0x1091d878c | ram 0x1091d878d | ram 0x1091d878e | ram 0x1091d878f | ram 0x1091d8790 | ram 0x1091dd36a | ram 0x11 | ram 0x2 | ram 0x4a | ram 0xa
  char v3 [16]; // q1 | ram 0x1091d8a26 | ram 0x1091d8a27 | ram 0x1091d8a28 | ram 0x1091d8a29 | ram 0x1091d8a2a | ram 0x1091d8a2b | ram 0x1091d8a2c | ram 0x1091d8a2d | ram 0x1091d8a2e | ram 0x1091d8a2f | ram 0x1091d8a30 | ram 0x1091d8a31 | ram 0x1091d8a32 | ram 0x1091d8a33 | ram 0x1091d8a34 | ram 0x1091d8a35 | ram 0x12
  char v4 [16]; // q0 | ram 0x1091d8a30 | ram 0x1091d8a31 | ram 0x1091d8a32 | ram 0x1091d8a33 | ram 0x1091d8a34 | ram 0x1091d8a35 | ram 0x1091d8a36 | ram 0x1091d8a37 | ram 0x1091d8a38 | ram 0x1091d8a39 | ram 0x1091d8a3a | ram 0x1091d8a3b | ram 0x1091d8a3c | ram 0x1091d8a3d | ram 0x1091d8a3e | ram 0x1091d8a3f
  char v5 [16]; // q0 | ram 0x1091d8b92 | ram 0x1091d8b93 | ram 0x1091d8b94 | ram 0x1091d8b95 | ram 0x1091d8b96 | ram 0x1091d8b97 | ram 0x1091d8b98 | ram 0x1091d8b99 | ram 0x1091d8b9a | ram 0x1091d8b9b | ram 0x1091d8b9c | ram 0x1091d8b9d | ram 0x1091d8b9e | ram 0x1091d8b9f | ram 0x1091d8ba0 | ram 0x1091d8ba1
  unsigned long v6; // tmp
  char v7 [8]; // stack - 0x50
  char ****v8; // d0 | stack - 0x30 | stack - 0x48 | x0 | x1 | x19
  char ****v9; // stack - 0x30 | x0 | x10 | x19
  char v10 [32]; // stack - 0xa0
  char v11 [32]; // stack - 0x80
  unsigned char ****v12; // q0 | stack - 0x30 | stack - 0x40 | x0 | x1 | x19 | x20 | x9
  unsigned char ****v13; // stack - 0x28 | x10
  char *v14; // sp
  unsigned char ****v15; // sp | x1
  char *v16; // sp
  char *v17; // sp
  char *v18; // sp
  bool v19; // tmpzr | zr
  unsigned char ****v20; // x0
  unsigned char ****v21; // x0
  unsigned char ****v22; // x0
  unsigned char ****v23; // x0
  unsigned char ****v24; // x0
  unsigned char ***v25; // d0 | q0 | ram 0x32 | ram 0xa | x0 | x1
  unsigned long *v26; // x0
  unsigned long v27; // d1 | q0 | ram 0x2a | ram 0x32 | x0 | x1 | x9
  unsigned long *v28; // x0
  char ****v29; // stack - 0x40 | x0
  unsigned char ****v30; // x0
  char (*v31)[16]; // ram 0x42 | x0 | x19 | x8
  unsigned char ****v32; // x1 | x20
  unsigned char ****v33; // sp | x1 | x20
  unsigned int v34; // w2
  unsigned char ***v35; // d1 | q0 | x2
  unsigned long *v36; // x0 | x3
  unsigned char ****v37; // stack - 0x38 | x8
  long v38; // x21
  unsigned char ***v39; // d1 | q1 | ram 0x1a
  unsigned char ***v40; // q1
  unsigned long v41; // q1 | ram 0x1a
  void *v42; // stack + 0x0
  char *****v43; // stack + 0x8 | x10
  void *v44; // stack + 0x10
  unsigned long v45; // stack + 0x18
  unsigned long v46; // stack + 0x28
  unsigned long v47; // stack + 0x30
  char v48 [16]; // q0 | ram 0x106fe70a0 | stack + 0x38
  unsigned long v49; // stack + 0x48 | x8
  unsigned long v50; // stack + 0x50 | x10
  unsigned long v51; // stack + 0x58
  unsigned long v52; // stack + 0x60
  unsigned long v53; // stack + 0x68
  unsigned int v54; // stack + 0x70
  unsigned int v55; // stack + 0x74 | w12
  unsigned long v56; // stack + 0x78
  char *****v57; // stack + 0x80 | x13
  char *v58; // stack + 0x88 | x8
  unsigned long v59; // stack + 0x90
  char ****v60; // stack + 0xb0
  unsigned long v61; // stack + 0xb8
  char ****v62; // stack - 0x60
  unsigned long v63; // stack - 0x58
  unsigned char ****v64; // stack - 0x38 | x8
  
  v14 = v7;
  v16 = v7;
  v8 = NULL;
  v12 = (char ****)0x1;
  v64 = NULL;
  v34 = 1;
  v36 = (unsigned long *)0x1;
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECselsIFnXOfRf_12delta_remote(&v8,0,1,1,1);
  *(char *)((long)v12 + (long)v64) = 0x92;
  v64 = (unsigned char ***)((long)v64 + 1);
  *(unsigned __int128 *)v2 = __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,*(unsigned int *)&a4[0x26]);
  if (v9 != (char ****)0x2) goto label_106f38704;
  v37 = (unsigned char ****)(unsigned long)*(unsigned char *)a4;
  v22 = (unsigned char ****)0x2;
  v23 = (unsigned char ****)0x2;
  v21 = (unsigned char ****)0x2;
  v25 = (unsigned char ***)0x2;
  v30 = (unsigned char ****)0x2;
  v29 = (char ****)0x2;
  v28 = (unsigned long *)0x2;
  v27 = 2;
  v26 = (unsigned long *)0x2;
  v24 = (unsigned char ****)0x2;
  v20 = (unsigned char ****)0x2;
  v31 = (char (*)[16])0x2;
  v19 = 1;
  v17 = v7;
  v18 = v7;
  v15 = (unsigned char ****)v7;
  v33 = v32;
  switch(*(unsigned char *)a4) {
    case 0:
    case 0x1c:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,1), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,5), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0xf],&v8);
        if ((v25) || (v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[6],&v8), v25)) goto label_106f3870c;
        goto label_106f37abc;
      }
      break;
    case 1:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,5), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[4],&v8);
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history13TimelineProbeENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 2:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,6), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,3), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[5],&v8);
        goto label_106f37f58;
      }
      break;
    case 3:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x1b), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[5],&v8);
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXs6z_NtCs3D23YHuNlAj_7deltadb7historyNtB7_23CompressedDeltaBatchIdsNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 4:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0xb), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,5), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[10],&v8);
        if (((v25) || (v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8), v25)) || (v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16encode_versionedINtNtB1a_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[7],&v8), v25)) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0xe],&v8);
label_106f382dc:
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtCshvfOvuTnwyl_21delta_remote_protocol14ThreadWorktreeENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[4],&v8);
        goto label_106f386d8;
      }
      break;
    case 5:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0xc;
label_106f38564:
        __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,v27);
        if (v9 == (char ****)0x2) {
          __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,1);
          v19 = v9 == (char ****)0x2;
          goto label_106f3858c;
        }
      }
      break;
    case 6:
    case 0x27:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0xd), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,1), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 7:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0xe;
label_106f384fc:
        __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,v27);
        if ((v9 == (char ****)0x2) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,1), v9 == (char ****)0x2)) {
          v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&((unsigned char *)a4)[1],&v8);
          goto label_106f386d8;
        }
      }
      break;
    case 8:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0x17;
label_106f38464:
        __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,v27);
        if ((v9 == (char ****)0x2) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,4), v9 == (char ****)0x2)) {
          v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[8],&v8);
          if ((v25) || ((v25 = (unsigned char ***)__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[4],&v8), v25 || (v25 = (unsigned char ***)__RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_ENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[10],&v8), v25)))) goto label_106f3870c;
          v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
          goto label_106f386d8;
        }
      }
      break;
    case 9:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x18), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,3), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[6],&v8);
        if ((v25) || (v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16encode_versionedINtNtB1a_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[9],&v8), v25)) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCshvfOvuTnwyl_21delta_remote_protocol16ThreadVisibilityENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 10:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x1a), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsl_CscrEF41KkH36_9versionedNtCshzAZL2CbgnI_4ulid4UlidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[2],&v8);
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtNtCs3D23YHuNlAj_7deltadb10repository3dag15RepositoryDeltaj1_ENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[4],&v8);
        goto label_106f386d8;
      }
      break;
    case 0xb:
      v37 = (unsigned char ****)&v9;
      v20 = (unsigned char ****)&v8;
      goto label_106f37b8c;
    case 0xc:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x1f), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,5), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0x1c],&v8);
        if (v25) goto label_106f3870c;
        v21 = &a4[1];
        v33 = (unsigned char ****)&v8;
        goto label_106f37d00;
      }
      break;
    case 0xd:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x20), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f382dc;
      }
      break;
    case 0xe:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if ((v9 != (char ****)0x2) || (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x21), v9 != (char ****)0x2)) goto label_106f38704;
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0);
      goto label_106f38700;
    case 0xf:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0x22;
        goto label_106f38564;
      }
      break;
    case 0x10:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0x23;
        goto label_106f38464;
      }
      break;
    case 0x11:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x24), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,3), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        if (v25) goto label_106f3870c;
        v23 = &a4[0xd];
        v33 = (unsigned char ****)&v8;
        goto label_106f38134;
      }
      break;
    case 0x12:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x25), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,1), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtCsa65VZgGohNJ_7user_id6UserIdENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 0x13:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0x26;
        goto label_106f38564;
      }
      break;
    case 0x14:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x27), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[6],&v8);
        if (v25) goto label_106f3870c;
        if (a4[1] == (unsigned char ***)0x2) {
          v25 = a4[3];
          v35 = a4[4];
          goto label_106f37af4;
        }
        if (a4[1] != (unsigned char ***)0x1) {
          v37 = (unsigned char ****)&v9;
          v31 = (char (*)[16])&v8;
          goto label_106f386f0;
        }
        v37 = (unsigned char ****)&v9;
        v31 = (char (*)[16])&v8;
        v33 = (unsigned char ****)0x1;
        goto label_106f386f4;
      }
      break;
    case 0x15:
      v37 = (unsigned char ****)&v9;
      v24 = (unsigned char ****)&v8;
      v33 = (unsigned char ****)0x2;
      goto label_106f38210;
    case 0x16:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (v9 == (char ****)0x2) {
        v27 = 0x29;
        goto label_106f384fc;
      }
      break;
    case 0x17:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x2a), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,4), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[10],&v8);
        if (((v25) || (v25 = (unsigned char ***)__RINvXsl_CscrEF41KkH36_9versionedNtCshzAZL2CbgnI_4ulid4UlidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[6],&v8), v25)) || (v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[8],&v8), v25)) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[2],&v8);
        goto label_106f386d8;
      }
      break;
    case 0x18:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x2b), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,6), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0x10],&v8);
        if (((v25) || (v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8), v25)) || (v25 = (unsigned char ***)__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[8],&v8), v25)) goto label_106f3870c;
        v22 = &a4[0xc];
        v33 = (unsigned char ****)&v8;
        goto label_106f37edc;
      }
      break;
    case 0x19:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x2c), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,4), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0xb],&v8);
        if (((v25) || (v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8), v25)) || (v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[4],&v8), v25)) goto label_106f3870c;
        a4 = &a4[7];
        goto label_106f386d0;
      }
      break;
    case 0x1a:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x2d), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,3), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[8],&v8);
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386c8;
      }
      break;
    case 0x1b:
      v25 = a4[2];
      v35 = a4[3];
label_106f37af4:
      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCselsIFnXOfRf_12delta_remote(&v8,v25,v35);
      goto label_106f385a0;
    case 0x1d:
label_106f38134:
      v25 = (unsigned char ***)__RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v23,v33);
      if (v25) goto label_106f3870c;
      v25 = (unsigned char ***)__RINvXsn_NtCs3D23YHuNlAj_7deltadb6remoteNtB6_30HistoryCheckpointBackfillRangeNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[3],&v8);
      goto label_106f386d8;
    case 0x1e:
    case 0x1f:
    case 0x20:
    case 0x22:
      goto label_106f386f4;
    case 0x21:
label_106f37f58:
      if ((v25) || (v25 = (unsigned char ***)__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8), v25)) goto label_106f3870c;
      v25 = (unsigned char ***)__RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_ENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[7],&v8);
      goto label_106f386d8;
    case 0x23:
label_106f37edc:
      v25 = (unsigned char ***)__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v22,v33);
      if (v25) goto label_106f3870c;
      v25 = (unsigned char ***)__RINvXs5_CscrEF41KkH36_9versionedbNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0x12],&v8);
label_106f386c8:
      if (v25) goto label_106f3870c;
      a4 = &a4[4];
label_106f386d0:
      v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(a4,&v8);
      goto label_106f386d8;
    case 0x24:
label_106f37b8c:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v37,v20,2);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x1e), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[4],&v8);
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 0x25:
label_106f37d00:
      v25 = (unsigned char ***)__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v21,v33);
      if (((v25) || (v25 = (unsigned char ***)__RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_ENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0x1e],&v8), v25)) || (v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history14TimelineOriginENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[5],&v8), v25)) goto label_106f3870c;
      v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history20TimelineForkMetadataENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[0xe],&v8);
      goto label_106f386d8;
    case 0x26:
label_106f38210:
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v37,v24,v33);
      if (((v9 == (char ****)0x2) && (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,0x28), v9 == (char ****)0x2)) && (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&v9,&v8,2), v9 == (char ****)0x2)) {
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        if (v25) goto label_106f3870c;
        v25 = (unsigned char ***)__RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[4],&v8);
        goto label_106f386d8;
      }
      break;
    case 0x28:
label_106f386f0:
      v33 = NULL;
label_106f386f4:
      __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(v37,v31,v33);
label_106f38700:
      if (v9 == (char ****)0x2) goto label_106f385a0;
      break;
    case 0x29:
label_106f3858c:
      if (v19) {
        v25 = (unsigned char ***)__RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16encode_versionedINtNtBy_3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
        goto label_106f386d8;
      }
      break;
    case 0x2a:
label_106f37abc:
      v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history21HistoryTimelineUpdateENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[9],&v8);
      if ((v25) || (v25 = (unsigned char ***)__RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb6remote22HistoryConnectionStateENtB6_9Versioned16encode_versionedIBv_hEECselsIFnXOfRf_12delta_remote(&a4[0xc],&v8), v25)) goto label_106f3870c;
      v25 = (unsigned char ***)__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb6remote31HistoryWideConnectionStateValueENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECselsIFnXOfRf_12delta_remote(&a4[1],&v8);
label_106f386d8:
      if (!v25) {
label_106f385a0:
        *(char *****)*a0 = v8;
        ((unsigned char *****)*a0)[1] = v12;
        *(unsigned char *****)a0[1] = v64;
        return;
      }
      goto label_106f3870c;
    case 0x2b:
    case 0x3a:
    case 0x4b:
    case 0x59:
    case 0x67:
    case 0xbb:
    case 0xea:
      goto label_106f51ffc;
    case 0x2c:
    case 0x3b:
    case 0x4c:
    case 0x5a:
    case 0x68:
    case 0xbc:
    case 0xeb:
      goto label_106f54814;
    case 0x2d:
    case 0x3c:
    case 0x4d:
    case 0x5b:
    case 0x69:
    case 0x84:
    case 0xbd:
    case 0xec:
      goto label_106f533ec;
    case 0x2e:
    case 0x3d:
    case 0x4e:
    case 0x5c:
    case 0x6a:
    case 0xbe:
    case 0xed:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(2,v32); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    default:
      v64 = (unsigned char ****)0x106f37a20;
      v12 = (unsigned char ****)&Stackfffffffffffffff0;
      goto label_106f51018;
    case 0x30:
    case 0x3f:
    case 0x47:
    case 0x50:
    case 0x5e:
    case 0x6c:
    case 0xc0:
    case 0xef:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(2,0x27); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x31:
    case 0x40:
    case 0x51:
    case 0x5f:
    case 0x6d:
    case 0xc1:
    case 0xf0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1c); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x32:
    case 0x41:
    case 0x52:
    case 0x60:
    case 0x6e:
    case 0xc2:
    case 0xf1:
      return;
    case 0x33:
    case 0x42:
    case 0x53:
    case 0x61:
    case 0x6f:
    case 0xc3:
    case 0xf2:
      dat_2 = (unsigned char ***)0x1099322e0;
      v25 = *a4;
      v35 = a4[1];
      v39 = a4[2];
      v40 = a4[3];
      dat_11 = (char)((unsigned long)v25 >> 0x38);
      dat_10 = (char)((unsigned long)v25 >> 0x30);
      dat_a = SUB86(v25,0);
      dat_12 = v35;
      dat_21 = (char)((unsigned long)v39 >> 0x38);
      dat_20 = (char)((unsigned long)v39 >> 0x30);
      dat_1a = SUB86(v39,0);
      dat_22 = v40;
      v25 = a4[5];
      *(unsigned __int128 *)v2 = *(char (*)[16])&a4[4];
      dat_2a = *(unsigned long *)*(char (*)[16])&a4[4];
      dat_32 = v25;
      memcpy(&dat_2a,&v2,0x10);
      dat_3a = (char)a0;
      return;
    case 0x34:
    case 0x43:
    case 0x54:
    case 0x62:
    case 0x70:
    case 0xc4:
    case 0xf3:
      memcpy(&dat_3a,&v2,0x10);
      memcpy(&dat_4a,&a2,0x10);
      return;
    case 0x35:
    case 0x44:
    case 0x55:
    case 99:
    case 0x71:
    case 0xc5:
    case 0xf4:
      v64 = (unsigned char ****)0x106f37a20;
      v12 = (unsigned char ****)&Stackfffffffffffffff0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v36 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
      if (v36) {
        *v36 = 0x109931f60;
        v6 = (unsigned long)dat_12;
        v27 = CONCAT17(dat_11,CONCAT16(dat_10,dat_a));
        v41 = CONCAT17(dat_21,CONCAT16(dat_20,dat_1a));
        v36[1] = (unsigned long)dat_2;
        v36[2] = v27;
        v36[3] = v6;
        v36[4] = v41;
        v27 = dat_2a;
        v36[5] = (unsigned long)dat_22;
        v36[6] = v27;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x36:
    case 0x45:
    case 0x56:
    case 100:
    case 0x72:
    case 0xc6:
    case 0xf5:
      v29 = (char ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1f,1);
      if (v29) {
        *v29 = (char ***)*(unsigned long *)&s_10911f438[0x1e4];
        v29[1] = (char ***)CONCAT17(s_10911f438[499],s_10911f438._492_7_);
        v1[1] = s_10911f438[500];
        v1[2] = s_10911f438[0x1f5];
        v1[3] = s_10911f438[0x1f6];
        v1[4] = s_10911f438[0x1f7];
        v1[5] = s_10911f438[0x1f8];
        v1[6] = s_10911f438[0x1f9];
        v1[7] = s_10911f438[0x1fa];
        v1[8] = s_10911f438[0x1fb];
        v1[9] = s_10911f438[0x1fc];
        v1[10] = s_10911f438[0x1fd];
        v1[0xb] = s_10911f438[0x1fe];
        v1[0xc] = s_10911f438[0x1ff];
        v1[0xd] = s_10911f438[0x200];
        v1[0xe] = s_10911f438[0x201];
        v1[0xf] = s_10911f438[0x202];
        v1[0] = s_10911f438[499];
        *(char (*)[16])((long)v29 + 0xf) = *(unsigned __int128 *)v1;
        v8 = (char ****)0x1f;
        v12 = v29;
        v64 = (unsigned char ****)0x1f;
        __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECselsIFnXOfRf_12delta_remote(&v8);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x38:
      return;
    case 0x39:
    case 0xba:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(2,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x48:
      v16 = v11;
      v63 = 0x106f37a20;
      v62 = (char ****)&Stackfffffffffffffff0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      goto label_106f547ec;
    case 0x49:
      goto label_106f4f818;
    case 0x4a:
    case 0x73:
    case 0xe9:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(2,0x70); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x57:
      v30 = (unsigned char ****)&v8;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v30); // return-dupe
      return;
    case 0x58:
      v61 = 0x106f37a20;
      v8 = v9;
      v12 = v32;
      v27 = 3;
      if (0x10000 <= v34)
        v27 = 4;
      v64 = (unsigned char ****)2;
      if (0x800 <= v34)
        v64 = (unsigned char ****)v27;
      if (v34 <= 0x7f)
        v64 = (unsigned char ****)0x1;
      if (!dat_109a3e0f8)
        return;
      v9 = (unsigned char ***)(2 - (long)v32);
      v13 = (unsigned char ****)&v8;
      v42 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v43 = &v12;
      v44 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v45 = 0;
      v49 = *v36;
      v50 = v36[1];
      v55 = *(unsigned int *)&v36[2];
      v51 = 1;
      v52 = 0x1091f15a2;
      v53 = 0xe;
      v57 = &v13;
      v56 = 0x109437455;
      v46 = 0;
      v47 = 0x1091f15a2;
      v48 = dat_106fe70a0;
      v54 = 1;
      v58 = &Stack0000000000000018;
      v59 = 0x10994cbb0;
      v60 = (char ****)&Stackfffffffffffffff0;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&Stack000000000000009f,&Stack0000000000000028);
      return;
    case 0x65:
      goto label_106f52c08;
    case 0x66:
      *(unsigned __int128 *)v2 = *(char (*)[16])((long)v37 + 0x9ee);
      v27 = *(unsigned long *)((long)v37 + 0x9fe);
      v41 = *(unsigned long *)((long)v37 + 0xa06);
      dat_11 = SUB161(*(unsigned __int128 *)v2,0xf);
      dat_10 = SUB161(*(unsigned __int128 *)v2,0xe);
      dat_a = SUB166(*(unsigned __int128 *)v2,8);
      dat_2 = SUB168(*(unsigned __int128 *)v2,0);
      dat_12 = (unsigned char ***)v27;
      dat_21 = (char)((unsigned long)v41 >> 0x38);
      dat_20 = (char)((unsigned long)v41 >> 0x30);
      dat_1a = (undefined6)v41;
      dat_22 = (unsigned char ***)*(unsigned long *)((long)v37 + 0xa0e);
      v8 = (char ****)0x28;
      v12 = v9;
      v64 = (unsigned char ****)0x28;
label_106f533ec:
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 0x74:
    case 0xab:
    case 0xdc:
      return;
    case 0x75:
    case 0x86:
    case 0x96:
    case 0xac:
    case 0xc9:
    case 0xdd:
    case 0xff:
label_106f547ec:
      v31 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c,1);
      if (!v31)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1c); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v37 = (unsigned char ****)0x1091dd36a;
      v17 = v16;
      memcpy(&v2,&s_1091dd07e[0x2ec],0x10);
label_106f54808:
      *v31 = *(unsigned __int128 *)v2;
      *(char (*)[16])((long)*v31 + 0xc) = *(char (*)[16])((long)v37 + 0xc);
      v18 = v17;
label_106f54814:
      *(unsigned long *)&v18[8] = 0x1c;
      *(char (**)[16])&v18[0x10] = v31;
      *(unsigned long *)&v18[0x18] = 0x1c;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v18[8]);
      return;
    case 0x76:
    case 0x87:
    case 0x97:
    case 0xad:
    case 0xb9:
    case 0xca:
    case 0xde:
      goto label_106f52014;
    case 0x77:
    case 0x88:
    case 0x98:
    case 0xae:
    case 0xcb:
    case 0xdf:
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v37);
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructNtNtCs3D23YHuNlAj_7deltadb3git22InsufficientGitHistoryEBV_(v7);
      return;
    case 0x78:
    case 0x89:
    case 0x99:
    case 0xaf:
    case 0xcc:
    case 0xe0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x79:
    case 0x8a:
    case 0x9a:
    case 0xb0:
    case 0xcd:
    case 0xe1:
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(2,v32);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x7a:
    case 0x8b:
    case 0x9b:
    case 0xb1:
    case 0xce:
    case 0xe2:
      goto label_106f5201c;
    case 0x7c:
    case 0x8d:
    case 0x9d:
    case 0xb3:
    case 0xd0:
    case 0xe4:
      return;
    case 0x7d:
    case 0x8e:
    case 0x9e:
    case 0xb4:
    case 0xd1:
    case 0xe5:
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructNtNtCshxvaOLs88l5_5alloc6string13FromUtf8ErrorECs3D23YHuNlAj_7deltadb(a0,v32);
      return;
    case 0x7e:
    case 0x8f:
    case 0x9f:
    case 0xb5:
    case 0xd2:
    case 0xe6:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v29 = (char ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e,1);
      if (!v29)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2e); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      *v29 = (char ***)*(unsigned long *)&s_1091d8468[0x2fb];
      v29[1] = (char ***)*(unsigned long *)&s_1091d8468[0x303];
      v29[2] = (char ***)*(unsigned long *)&s_1091d8468[0x30b];
      v29[3] = (char ***)CONCAT26(*(unsigned short *)&s_1091d8468[0x319],s_1091d8468._787_6_);
      v2[2] = s_1091d8468[0x31b];
      v2[3] = s_1091d8468[0x31c];
      v2[4] = s_1091d8468[0x31d];
      v2[5] = s_1091d8468[0x31e];
      v2[6] = s_1091d8468[799];
      v2[7] = s_1091d8468[800];
      v2[8] = s_1091d8468[0x321];
      v2[9] = s_1091d8468[0x322];
      v2[10] = s_1091d8468[0x323];
      v2[0xb] = s_1091d8468[0x324];
      v2[0xc] = s_1091d8468[0x325];
      v2[0xd] = s_1091d8468[0x326];
      v2[0xe] = s_1091d8468[0x327];
      v2[0xf] = s_1091d8468[0x328];
      v2[0] = s_1091d8468[0x319];
      v2[1] = s_1091d8468[0x31a];
label_106f52c08:
      *(char (*)[16])((long)v29 + 0x1e) = *(unsigned __int128 *)v2;
      v8 = (char ****)0x2e;
      v64 = (unsigned char ****)0x2e;
      v12 = v29;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 0x7f:
    case 0x90:
    case 0xa0:
    case 0xb6:
    case 0xd3:
    case 0xe7:
      _OUTLINED_FUNCTION_0("BN_STACK_pop","ctx.c"); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x80:
      v27 = *(unsigned long *)(v38 + 0x28);
      *(unsigned __int128 *)v2 = *(char (*)[16])(v38 + 0x20);
      dat_2a = *(unsigned long *)*(char (*)[16])(v38 + 0x20);
      dat_32 = (unsigned char ***)v27;
      memcpy(&dat_2a,&v2,0x10);
      dat_3a = a4;
      dat_42 = a0;
      return;
    case 0x81:
      goto label_106f50fe8;
    case 0x82:
      return;
    case 0x83:
      v29 = (char ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(2,v32);
      if (v29) {
        *v29 = (char ***)*(unsigned long *)&s_1091d8ad6[0xb0];
        v29[1] = (char ***)CONCAT44(*(unsigned int *)&s_1091d8ad6[0xbc],*(unsigned int *)&s_1091d8ad6[0xb8]);
        v5[4] = s_1091d8ad6[0xc0];
        v5[5] = s_1091d8ad6[0xc1];
        v5[6] = s_1091d8ad6[0xc2];
        v5[7] = s_1091d8ad6[0xc3];
        v5[8] = s_1091d8ad6[0xc4];
        v5[9] = s_1091d8ad6[0xc5];
        v5[10] = s_1091d8ad6[0xc6];
        v5[0xb] = s_1091d8ad6[199];
        v5[0xc] = s_1091d8ad6[200];
        v5[0xd] = s_1091d8ad6[0xc9];
        v5[0xe] = s_1091d8ad6[0xca];
        v5[0xf] = s_1091d8ad6[0xcb];
        v5[0] = s_1091d8ad6[0xbc];
        v5[1] = s_1091d8ad6[0xbd];
        v5[2] = s_1091d8ad6[0xbe];
        v5[3] = s_1091d8ad6[0xbf];
        *(char (*)[16])((long)v29 + 0xc) = *(unsigned __int128 *)v5;
        v8 = (char ****)0x1c;
        v12 = v29;
        v64 = (unsigned char ****)0x1c;
        __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1c); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x85:
    case 0x95:
    case 0xfe:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1c); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0x92:
      goto label_106f50000;
    case 0x93:
      goto label_106f54808;
    case 0x94:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(2,0x1f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xa1:
      memcpy(&dat_5a,&v2,0x10);
      memcpy(&dat_6a,&a3,0x10);
      dat_2 = (unsigned char ***)0x109931898;
      dat_7a = *(unsigned char ****)a0[4];
      memcpy(&dat_3a,&a2,0x10);
      return;
    case 0xa2:
      memcpy(&dat_2a,&v2,0x10);
      *(unsigned __int128 *)v2 = a0[1];
      dat_3a = *a0;
      memcpy(&dat_4a,&v2,0x10);
      return;
    case 0xa3:
      return;
    case 0xa4:
      goto label_106f51020;
    case 0xa5:
    case 0xd9:
      v64 = (unsigned char ****)0x106f37a20;
      a0 = (char (*)[16])0x2;
      a4 = v32;
      v12 = (unsigned char ****)&Stackfffffffffffffff0;
      goto label_106f4f7e8;
    case 0xa6:
    case 0xf6:
      dat_12 = SUB168(*(unsigned __int128 *)v2,8);
      dat_11 = SUB161(*(unsigned __int128 *)v2,7);
      dat_10 = SUB161(*(unsigned __int128 *)v2,6);
      dat_a = SUB166(*(unsigned __int128 *)v2,0);
      dat_22 = SUB168(*(unsigned __int128 *)a2,8);
      dat_21 = SUB161(*(unsigned __int128 *)a2,7);
      dat_20 = SUB161(*(unsigned __int128 *)a2,6);
      dat_1a = SUB166(*(unsigned __int128 *)a2,0);
      v25 = a4[5];
      *(unsigned __int128 *)v2 = *(char (*)[16])&a4[4];
      dat_2a = *(unsigned long *)*(char (*)[16])&a4[4];
      dat_32 = v25;
      memcpy(&dat_2a,&v2,0x10);
label_106f50fe8:
      *(unsigned __int128 *)v2 = a0[1];
      dat_3a = *a0;
      memcpy(&dat_4a,&v2,0x10);
      return;
    case 0xa7:
    case 0xf7:
      v25 = v37[1];
      dat_2 = *v37;
      dat_11 = (char)((unsigned long)v25 >> 0x38);
      dat_10 = (char)((unsigned long)v25 >> 0x30);
      dat_a = SUB86(v25,0);
      *(unsigned __int128 *)v2 = *(char (*)[16])((long)v37 + 0xf);
      dat_20 = SUB161(*(unsigned __int128 *)v2,0xf);
      dat_1a = SUB166(*(unsigned __int128 *)v2,9);
      dat_12 = SUB168(*(unsigned __int128 *)v2,1);
      dat_11 = SUB161(*(unsigned __int128 *)v2,0);
      v37 = (unsigned char ****)0x1f;
      v8 = (char ****)0x1f;
      v12 = v9;
      v64 = v37; // return-dupe
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 0x91:
    case 0xd4:
      dat_2 = s_1091dd07e[0x28d];
      dat_3 = s_1091dd07e[0x28e];
      dat_4 = s_1091dd07e[0x28f];
      dat_5 = s_1091dd07e[0x290];
      dat_6 = s_1091dd07e[0x291];
      dat_7 = s_1091dd07e[0x292];
      dat_8 = s_1091dd07e[0x293];
      dat_9 = s_1091dd07e[0x294];
      dat_a = s_1091dd07e[0x295];
      dat_b = s_1091dd07e[0x296];
      dat_c = s_1091dd07e[0x297];
      dat_d = s_1091dd07e[0x298];
      dat_e = s_1091dd07e[0x299];
      dat_f = s_1091dd07e[0x29a];
      dat_1a = SUB146(s_1091dd07e._669_14_,8);
      dat_12 = (unsigned long)s_1091dd07e._669_14_;
      dat_11 = SUB21(*(unsigned short *)&s_1091dd07e[0x29b],1);
      dat_10 = (char)*(unsigned short *)&s_1091dd07e[0x29b];
      v8 = (char ****)0x1e;
      v12 = v9;
      v64 = (unsigned char ****)0x1e;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 0xa8:
    case 0xf8:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(2,0x68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xa9:
      goto label_106f50008;
    case 0xaa:
      v64 = v37;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 0xb7:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xb8:
    case 0xd5:
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(2);
      return;
    case 199:
      *(unsigned __int128 *)v2 = *(char (*)[16])((long)v37 + 0x231);
      *(unsigned __int128 *)v3 = *(char (*)[16])((long)v37 + 0x241);
      dat_11 = SUB161(*(unsigned __int128 *)v2,0xf);
      dat_10 = SUB161(*(unsigned __int128 *)v2,0xe);
      dat_a = SUB166(*(unsigned __int128 *)v2,8);
      dat_2 = SUB168(*(unsigned __int128 *)v2,0);
      dat_21 = SUB161(*(unsigned __int128 *)v3,0xf);
      dat_20 = SUB161(*(unsigned __int128 *)v3,0xe);
      dat_1a = SUB166(*(unsigned __int128 *)v3,8);
      dat_12 = SUB168(*(unsigned __int128 *)v3,0);
      v8 = (char ****)0x20;
      v12 = v9;
      v64 = (unsigned char ****)0x20;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 200:
      v8 = (char ****)0x1c;
      v12 = v9;
      v64 = (unsigned char ****)0x1c;
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
      return;
    case 0xd6:
      goto label_106f4ffec;
    case 0xd7:
      v14 = v10;
label_106f51ffc:
      *(unsigned char *****)&v14[0x30] = a4;
      *(char (**)[16])&v14[0x38] = a0;
      *(char **)&v14[0x40] = &Stackfffffffffffffff0;
      *(unsigned long *)&v14[0x48] = 0x106f37a20;
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v14);
      v15 = (unsigned char ****)v14;
      a0 = v31;
label_106f52014:
      v31 = a0;
      v33 = v15;
label_106f5201c:
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorECs3D23YHuNlAj_7deltadb(v31,v33);
      return;
    case 0xd8:
      goto label_106f51030;
    case 0xda:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(2,v32); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xdb:
label_106f51018:
      a0 = (char (*)[16])0x2;
      a4 = v32;
label_106f51020:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8);
label_106f51030:
      if (v28) {
        v25 = a4[1];
        v35 = a4[2];
        v39 = a4[3];
        v28[1] = (unsigned long)*a4;
        v28[2] = (unsigned long)v25;
        v28[3] = (unsigned long)v35;
        v28[4] = (unsigned long)v39;
        v25 = a4[5];
        v28[5] = (unsigned long)a4[4];
        v28[6] = (unsigned long)v25;
        v25 = ((unsigned char ****)*a0)[1];
        v35 = *(unsigned char ****)a0[1];
        v39 = ((unsigned char ****)a0[1])[1];
        v28[7] = (unsigned long)*(unsigned char ****)*a0;
        v28[8] = (unsigned long)v25;
        *v28 = 0x109932190;
        v28[9] = (unsigned long)v35;
        v28[10] = (unsigned long)v39;
        v28[0xb] = (unsigned long)*(unsigned char ****)a0[2];
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xe8:
      v13 = (char ****)0x106f37a20;
      v9 = (char ****)&Stackfffffffffffffff0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v29 = (char ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21,1);
      if (v29) {
        *(char *)&v29[4] = 's';
        *(char (*)[16])v29 = *(unsigned __int128 *)&s_1091d8ad6[0x42];
        *(char (*)[16])&v29[2] = *(unsigned __int128 *)&s_1091d8ad6[0x52];
        v8 = (char ****)0x21;
        v12 = v29;
        v64 = (unsigned char ****)0x21;
        __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x21); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    case 0xf9:
      v64 = (unsigned char ****)0x106f37a20;
      v12 = (unsigned char ****)&Stackfffffffffffffff0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v27 = 0x48;
      v33 = (unsigned char ****)0x8;
      a0 = (char (*)[16])0x2;
      a4 = v32;
label_106f4ffec:
      v31 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v27,v33);
      if (!v31)
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      *(unsigned char ****)*v31 = (unsigned char ***)0x109931940;
label_106f50000:
      v25 = a4[1];
      *(unsigned __int128 *)a2 = *(char (*)[16])&a4[2];
      ((unsigned char ****)*v31)[1] = *a4;
      *(unsigned char ****)v31[1] = v25;
label_106f50008:
      *(char (*)[16])((long)v31[1] + 8) = *(unsigned __int128 *)a2;
      v25 = a4[5];
      ((unsigned char ****)v31[2])[1] = a4[4];
      *(unsigned char ****)v31[3] = v25;
      v25 = ((unsigned char ****)*a0)[1];
      ((unsigned char ****)v31[3])[1] = *(unsigned char ****)*a0;
      *(unsigned char ****)v31[4] = v25;
      return;
    case 0xfa:
      memcpy(&dat_3a,&v2,0x10);
      memcpy(&dat_4a,&a2,0x10);
      return;
    case 0xfb:
label_106f4f7e8:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v26 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
      if (!v26)
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      *v26 = 0x1099325b8;
      v25 = a4[1];
      v35 = a4[2];
      v39 = a4[3];
      v26[1] = (unsigned long)*a4;
      v26[2] = (unsigned long)v25;
      v26[3] = (unsigned long)v35;
      v26[4] = (unsigned long)v39;
      *(unsigned __int128 *)v2 = *(char (*)[16])&a4[4];
label_106f4f818:
      *(char (*)[16])&v26[5] = *(unsigned __int128 *)v2;
      v25 = ((unsigned char ****)*a0)[1];
      v26[7] = (unsigned long)*(unsigned char ****)*a0;
      v26[8] = (unsigned long)v25;
      v26[9] = (unsigned long)*(unsigned char ****)a0[1];
      return;
    case 0xfc:
      __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v30);
      return;
    case 0xfd:
      v29 = (char ****)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2a,1);
      if (v29) {
        v3[10] = s_1091d8468[0x5c8];
        v3[0xb] = s_1091d8468[0x5c9];
        v3[0xc] = s_1091d8468[0x5ca];
        v3[0xd] = s_1091d8468[0x5cb];
        v3[0xe] = s_1091d8468[0x5cc];
        v3[0xf] = s_1091d8468[0x5cd];
        v3[0] = s_1091d8468[0x5be];
        v3[1] = s_1091d8468[0x5bf];
        v3[2] = s_1091d8468[0x5c0];
        v3[3] = s_1091d8468[0x5c1];
        v3[4] = s_1091d8468[0x5c2];
        v3[5] = s_1091d8468[0x5c3];
        v3[6] = s_1091d8468[0x5c4];
        v3[7] = s_1091d8468[0x5c5];
        v3[8] = s_1091d8468[0x5c6];
        v3[9] = s_1091d8468[0x5c7];
        *v29 = (char ***)*(unsigned long *)&s_1091d8468[0x5ae];
        v29[1] = (char ***)*(unsigned long *)&s_1091d8468[0x5b6];
        *(char (*)[16])&v29[2] = *(unsigned __int128 *)v3;
        v4[6] = s_1091d8468[0x5ce];
        v4[7] = s_1091d8468[0x5cf];
        v4[8] = s_1091d8468[0x5d0];
        v4[9] = s_1091d8468[0x5d1];
        v4[10] = s_1091d8468[0x5d2];
        v4[0xb] = s_1091d8468[0x5d3];
        v4[0xc] = s_1091d8468[0x5d4];
        v4[0xd] = s_1091d8468[0x5d5];
        v4[0xe] = s_1091d8468[0x5d6];
        v4[0xf] = s_1091d8468[0x5d7];
        v4[0] = s_1091d8468[0x5c8];
        v4[1] = s_1091d8468[0x5c9];
        v4[2] = s_1091d8468[0x5ca];
        v4[3] = s_1091d8468[0x5cb];
        v4[4] = s_1091d8468[0x5cc];
        v4[5] = s_1091d8468[0x5cd];
        *(char (*)[16])((long)v29 + 0x1a) = *(unsigned __int128 *)v4;
        v8 = (char ****)0x2a;
        v12 = v29;
        v64 = (unsigned char ****)0x2a;
        __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(&v8);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    
  }
label_106f38704:
  v25 = (unsigned char ***)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCselsIFnXOfRf_12delta_remote(v9,v13);
label_106f3870c:
  *(unsigned char ****)*a0 = (unsigned char ***)0xffffffffffffffff;
  ((unsigned char ****)*a0)[1] = v25;
  if (!v8)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v8,1);
  return;
}
