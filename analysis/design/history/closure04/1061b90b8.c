// Generated c pseudocode; not original source.
// Address: 0x1061b90b8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1b_3map3MapINtNtB4_9into_iter8IntoIterTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtB2N_7history14HistoryVersionEENCNvMsj_NtB3t_3dagNtB47_10HistoryDag24timeline_origin_versions0ENCB41_s_0EB3r_EB2N_(unsigned long *a0,unsigned long *a1)
{
  unsigned long v1; // stack - 0x70 | stack - 0x88 | stack - 0x98 | stack - 0xb0 | x19 | x22 | x8
  unsigned long v2; // stack - 0x100 | x23
  char (*v3)[16]; // stack - 0xf0 | x20 | x23 | x27
  char *v4; // stack - 0xe8 | x20
  undefined8 v5; // stack - 0xb8 | x25
  unsigned long v6; // stack - 0x98 | x19 | x8
  char v7 [16]; // q0 | stack - 0xb8 | x25 | x8
  void *v8; // stack - 0x90 | x0 | x26
  void *v9; // x0 | x26
  char (*v10)[16]; // stack - 0xf0 | x0 | x20 | x23 | x27
  unsigned long v11; // stack - 0xd0 | x0 | x21 | x8
  unsigned long *v12; // x22 | x8
  unsigned long v13; // x10 | x23 | x28 | x8
  unsigned long *v14; // x22 | x8
  unsigned long *v15; // x22 | x8
  long v16; // x22
  unsigned long v17; // stack - 0x40 | x24
  unsigned long v18; // x20 | x21 | x26
  char (*v19)[16]; // stack - 0xf0 | x20 | x23 | x27
  char v20 [16]; // q0 | stack - 0xb8
  char v21 [16]; // d1 | q1 | stack - 0xa8
  unsigned long v22; // stack - 0x98 | x19 | x8
  unsigned long v23; // stack - 0x70 | stack - 0x88 | stack - 0x98 | stack - 0xb0 | x19 | x22 | x8
  unsigned long v24; // stack - 0x70 | stack - 0x88 | stack - 0x98 | stack - 0xb0 | x19 | x22 | x8
  
  v2 = a1[2];
  v18 = a1[3];
  v3 = (char (*)[16])*a1;
  v13 = a1[1];
  v19 = v3;
  if (v13 != v18) {
    v11 = a1[4];
    do {
      v6 = v22;
      v5 = *(unsigned long *)v7;
      v20 = *(char (*)[16])(v13 + 0x20);
      *(unsigned __int128 *)v21 = *(char (*)[16])(v13 + 0x30);
      v13 += 0x48;
      a1[1] = v13;
      v1 = *(unsigned long *)&v7[8];
      v4 = (char *)*(unsigned long *)v7;
      if (v22 <= 1) {
        v1 = v22;
        v4 = v7;
      }
      v17 = v1 << 5;
      memcpy(&v7,&v20,0x10);
      if (2 <= v1) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,8);
        if (!v9) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v17); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v9,v4,v17);
        v8 = v9;
        v24 = v1;
        v23 = v1;
        if (!__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v11,&v8)) goto label_1061b9128;
label_1061b9208:
        if (2 <= v6)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v6 << 5,8);
      }
      else {
        memcpy(&v8,v4,v17);
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v11,&v8)) goto label_1061b9208;
label_1061b9128:
        *(unsigned long *)v19[2] = v22;
        *v19 = *(unsigned __int128 *)v7;
        *(unsigned long *)v19[1] = *(unsigned long *)v21;
        *(unsigned long *)&v19[1][8] = *(unsigned long *)&v21[8];
        v19 = (char (*)[16])&v19[2][8];
      }
    } while (v13 != v18);
    v13 = a1[1];
    v18 = a1[3];
  }
  v11 = v2 * 0x48;
  if (v18 - v13) {
    v18 = (v18 - v13) / 0x48;
    v12 = (unsigned long *)(v13 + 0x40);
    v14 = (unsigned long *)(v13 + 0x40);
    do {
      v15 = &v14[9];
      if (2 <= *v14)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[-4],*v14 << 5,8);
      v18 -= 1;
      v12 = v15;
      v14 = v15;
    } while (v18);
  }
  if ((v2) && (v16 = (v11 / 0x28) * 0x28, v11 % 0x28)) {
    if (0x28 <= v11) { // branch-flip
      v10 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc14___rust_realloc(v3,v11,8,v16);
      if (!v10) {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,v16);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v17);
      }
    }
    else {
      v10 = (char (*)[16])0x8;
      if (v11)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v11,8);
    }
  }
  else {
    v10 = v3;
  }
  *a0 = v11 / 0x28;
  a0[1] = (unsigned long)v10;
  a0[2] = ((unsigned long)((long)v19 - (long)v3) >> 3) * -0x3333333333333333;
  return;
}
