// Generated c pseudocode; not original source.
// Address: 0x1062f4650; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20TransactionalStorage36new_with_initialized_worker_backends(char (*a0)[16],char (*a1)[16],unsigned long *a2,char (*a3)[16],char (*a4)[16],unsigned int a5) // return-dupe x3
{
  unsigned long *v1; // stack - 0x178 | x23 | x26
  char v2 [16]; // d1 | q0 | q1 | stack - 0x140 | stack - 0x214 | stack - 0x218 | stack - 0x21c | stack - 0x220
  char v3 [16]; // d0 | q0 | q1 | q2 | stack - 0x1a8 | stack - 0x1ac | stack - 0x1b0 | stack - 0x1d0 | stack - 0x214 | stack - 0x218 | stack - 0x21c | stack - 0x220 | w8 | w9 | x10 | x19
  char v4 [16]; // q0 | q2 | stack - 0x1b0 | stack - 0x1d0 | stack - 0x214 | stack - 0x218 | stack - 0x21c | stack - 0x220 | x8
  char v5 [16]; // q0 | stack - 0x214 | stack - 0x218 | w8
  char v6 [16]; // stack - 0x1c8
  char v7 [16]; // stack - 0x1a8
  char v8 [16]; // stack - 0x1c8
  char v9 [16]; // stack - 0x188
  char (*v10)[16]; // stack - 0x1a0 | stack - 0x210 | stack - 0x250 | x0 | x23 | x26 | x4
  char (*v11)[16]; // stack - 0x1b0 | stack - 0x1c8 | stack - 0x228 | stack - 0x2a8 | stack - 0x2c0 | stack - 0x2f8 | x0 | x19 | x26 | x3 | x8 | x9
  char (*v12)[16]; // stack - 0x190 | stack - 0x278 | stack - 0x2c8 | x2 | x25 | x8
  char (*v13)[16]; // stack - 0x180 | stack - 0x2e0 | x0 | x12 | x24 | x8
  int v14; // stack - 0x220
  int v15; // stack - 0x218 | stack - 0x220
  int v16; // stack - 0x21c
  int v17; // stack - 0x214 | stack - 0x21c
  char (*v18)[16]; // stack - 0x210 | stack - 0x2f0 | x8
  int v19 [4]; // stack - 0x1ac | stack - 0x1b0 | stack - 0x214 | stack - 0x218 | stack - 0x21c | stack - 0x220 | w8 | w9
  long *v20; // stack - 0x268 | x0 | x10 | x26 | x8
  char (*v21)[16]; // stack - 0x190 | stack - 0x278 | stack - 0x280 | x0 | x11 | x25 | x8
  char (*v22)[16]; // stack - 0x278 | stack - 0x280 | x0 | x11 | x21 | x8
  char (*v23)[16]; // stack - 0x168 | stack - 0x290 | stack - 0x2a0 | x0 | x10 | x14 | x8 | x9
  char (*v24)[16]; // stack - 0x288 | x0 | x10 | x22 | x8
  char v25 [16]; // q1 | stack - 0x190 | stack - 0x200
  char (*v26)[16]; // stack - 0x1c0 | stack - 0x238 | stack - 0x300 | x0 | x12 | x21 | x8
  char (*v27)[16]; // stack - 0x1a0 | stack - 0x1c8 | stack - 0x230 | stack - 0x2f8 | x0 | x19 | x21 | x8 | x9
  char (*v28)[16]; // stack - 0x258 | x0
  char (*v29)[16]; // stack - 0x130 | stack - 0x1b0 | stack - 0x260 | stack - 0x2b0 | x0 | x11 | x15 | x21 | x8
  long v30; // q0 | stack - 0x1a0 | stack - 0x218 | stack - 0x220 | tmp_ldxn | x1 | x20 | x8 | x9
  long v31; // stack - 0x218 | stack - 0x2f0 | tmp_ldxn | x0 | x1 | x19 | x23 | x8 | x9
  unsigned long v32; // tmp_ldxn | x22 | x8
  long v33; // tmp_ldxn | x10 | x11 | x12 | x13 | x19 | x21 | x23
  char v34; // w0
  char (*v35)[16]; // stack - 0x198 | x0 | x19 | x22
  char (*v36)[16]; // stack - 0x278 | stack - 0x280 | stack - 0x2d0 | x0 | x21 | x8
  long *v37; // stack - 0x150 | stack - 0x268 | x0 | x21 | x22 | x26 | x8
  char (*v38)[16]; // stack - 0x130 | stack - 0x1b0 | stack - 0x2b0 | x0 | x11 | x15 | x8
  char (*v39)[16]; // stack - 0x1a0 | stack - 0x210 | stack - 0x250 | x0 | x23
  char (*v40)[16]; // stack - 0x248 | x0 | x21
  char (*v41)[16]; // stack - 0x158 | stack - 0x1b0 | stack - 0x1d0 | stack - 0x208 | stack - 0x230 | stack - 0x248 | stack - 0x258 | stack - 0x260 | stack - 0x280 | stack - 0x2d0 | x0 | x21 | x23 | x8 | x9
  char (*v42)[16]; // stack - 0x1c8 | stack - 0x2f8 | x0 | x19 | x9
  char (*v43)[16]; // stack - 0x1c0 | stack - 0x300 | x0 | x8
  undefined8 v44; // q0 | stack - 0x1a8 | stack - 0x218 | x10 | x19 | x2 | x8 | x9
  char (*v45)[16]; // stack - 0x180 | stack - 0x1b0 | stack - 0x2a8 | x0 | x19 | x28 | x8
  char (*v46)[16]; // stack - 0x1a0 | stack - 0x210 | stack - 0x238 | stack - 0x250 | x0 | x21 | x23 | x26 | x4
  char v47 [16]; // d0 | q0 | q1 | stack - 0x180
  char v48 [16]; // d0 | q0
  char v49 [16]; // d0 | q0
  char v50 [16]; // d0 | q0
  char v51 [16]; // d0 | q0
  char v52 [16]; // d0 | q0
  char v53 [16]; // d0 | q0
  char v54 [16]; // d0 | q0
  char v55 [16]; // d0 | q0
  char v56 [16]; // d0 | q0
  char v57 [16]; // d0 | q0
  char v58 [12]; // w1:x0
  char (*v59)[16]; // stack - 0x158 | stack - 0x2b8 | x19 | x26 | x8 | x9
  char (*v60)[16]; // stack - 0x168 | stack - 0x290 | stack - 0x2a0 | x0 | x10 | x14 | x8 | x9
  long v61; // stack - 0x1d0 | stack - 0x298 | x8
  unsigned long v62; // stack - 0x270
  char (*v63)[16]; // stack - 0x1a0 | stack - 0x250 | x0 | x23
  char (*v64)[16]; // stack - 0x248 | x0 | x21
  unsigned long v65; // stack - 0x240
  char (*v66)[16]; // stack - 0x228 | x0 | x19 | x23
  char (*v67)[16]; // stack - 0x1a0 | stack - 0x210 | stack - 0x2f0 | x23 | x8 | x9
  char (*v68)[16]; // stack - 0x208 | x21 | x9
  char v69 [16]; // q0 | stack - 0x180 | stack - 0x1f0
  char (*v70)[16]; // stack - 0x170 | stack - 0x1e0 | x11
  char v71 [16]; // d1 | q1 | q3 | stack - 0x1a0 | stack - 0x1c0 | stack - 0x208 | stack - 0x210
  char v72 [16]; // d0 | d1 | q0 | q1 | q3 | stack - 0x198 | stack - 0x1a0 | stack - 0x1c0 | stack - 0x218 | stack - 0x220 | x20 | x8
  char v73 [16]; // q0 | q1 | stack - 0x190
  char v74 [16]; // q0 | q1 | stack - 0x180 | stack - 0x240
  char (*v75)[16]; // d0 | stack - 0x170 | x0 | x11 | x22
  char (*v76)[16]; // q0 | stack - 0x168 | stack - 0x290 | stack - 0x2a0 | x0 | x10 | x14
  char (*v77)[16]; // d1 | stack - 0x160 | stack - 0x238 | stack - 0x248 | x0 | x12 | x21
  char (*v78)[16]; // q1 | stack - 0x158 | stack - 0x2b8 | x26 | x8 | x9
  long *v79; // d0 | stack - 0x150 | stack - 0x268 | x10 | x26 | x8
  char (*v80)[16]; // q0 | stack - 0x130 | stack - 0x148 | stack - 0x1b0 | stack - 0x2b0 | x0 | x11 | x15 | x8
  char (*v81)[16]; // d0 | stack - 0x130 | stack - 0x1b0 | stack - 0x2b0 | x0 | x11 | x15 | x8
  unsigned long v82; // q0 | stack - 0x128
  unsigned long v83; // d1 | stack - 0x120
  unsigned long v84; // q1 | stack - 0x118
  unsigned long v85; // d0 | stack - 0x110
  unsigned long v86; // q0 | stack - 0x108
  unsigned long v87; // stack - 0x100 | x8
  char v88; // stack - 0xa8
  
  v46 = (char (*)[16])(unsigned long)a5;
  v41 = (char (*)[16])v19;
  if (dat_1099f75b8) goto label_1062f5594;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v60 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
  v10 = v46;
  v11 = a4;
  v12 = a3;
  v13 = a0;
  while( true ) {
    if (!v60) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
label_1062f55e4:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
label_1062f55f0:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
label_1062f55fc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
      (*(void *)SoftwareBreakpoint(1,0x1062f560c))(); // jump-as-call, return-dupe
      return;
    }
    *(unsigned long *)&v47[8] = 1;
    *(unsigned long *)v47 = 1;
    *v60 = *(unsigned __int128 *)v47;
    v44 = 0;
    if (!(int)v10)
      v44 = 0x1000000;
    *(unsigned long *)v60[1] = v44;
    v23 = v60;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8);
    a4 = v11;
    v46 = v10;
    a0 = v13;
    a3 = v12;
    if (v35) {
      *(unsigned long *)&v48[8] = 1;
      *(unsigned long *)v48 = 1;
      *(unsigned __int128 *)v47 = ZEXT816(0);
      *v35 = *(unsigned __int128 *)v48;
      v35[1] = *(unsigned __int128 *)v47;
      v35[2] = *(unsigned __int128 *)v47;
      v35[3] = *(unsigned __int128 *)v47;
      v35[4] = *(unsigned __int128 *)v47;
      v35[5] = *(unsigned __int128 *)v47;
      v35[6] = *(unsigned __int128 *)v47;
      v35[7] = *(unsigned __int128 *)v47;
      v24 = v35;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v36 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
      if (!v36) goto label_1062f557c;
      *(unsigned long *)&v49[8] = 1;
      *(unsigned long *)v49 = 1;
      *v36 = *(unsigned __int128 *)v49;
      *(unsigned long *)v36[8] = 2;
      *(unsigned long *)v36[0x10] = 0;
      *(unsigned long *)&v36[0x10][8] = 0;
      *(unsigned long *)v36[0x18] = 0;
      *(unsigned long *)&v36[0x18][8] = 0;
      v36[0x28] = ZEXT816(0);
      v36[0x29] = ZEXT816(0);
      v36[0x2a] = *(unsigned __int128 *)v49;
      v30 = *(long *)*v36;
      *(long *)*v36 = v30 + 1;
      if (v30 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
        return;
      }
      v37 = NULL;
      v22 = v36;
      v21 = v36;
      v62 = 0;
      v30 = *(long *)v12[1];
      if (v30) { // branch-flip
        (*(void *)a2[0x1f])(v3,a1);
        v44 = *(unsigned long *)&v3[8];
        if (*(unsigned int *)v3 == -1) {
          v19[3] = SUB164(dat_10994f728,0xc);
          v19[2] = SUB164(dat_10994f728,8);
          v19[1] = SUB164(dat_10994f728,4);
          v19[0] = SUB164(dat_10994f728,0);
          v68 = SUB168(dat_10994f738,8);
          v67 = SUB168(dat_10994f738,0);
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage5state6NodeIdNtBS_14WeakNodeHandleEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1D_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBW_(v19,v30,v25,1);
          v31 = 0;
          do {
            v33 = v31 + 1;
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapjyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs3D23YHuNlAj_7deltadb(v19,v31,v44);
            v31 = v33;
          } while (v30 != v33);
          *(unsigned int *)&v4[4] = v19[1];
          *(unsigned int *)v4 = v19[0];
          *(unsigned int *)&v4[8] = v19[2];
          *(unsigned int *)&v4[0xc] = v19[3];
          *(unsigned long *)&v71[8] = (unsigned long)v68;
          *(unsigned long *)v71 = (unsigned long)v67;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v37 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
          if (v37) {
            *v37 = 1;
            v37[1] = 1;
            *(char (*)[16])&v37[7] = *(unsigned __int128 *)v4;
            v31 = v44 + 1;
            if (v44 == -1)
              v31 = -1;
            v37[2] = 0;
            v37[3] = 0;
            v37[5] = 0;
            v37[6] = 0;
            v37[4] = 8;
            *(char (*)[16])&v37[9] = *(unsigned __int128 *)v71;
            v37[0xb] = v44;
            v37[0xc] = v31;
            v37[0xd] = 0;
            goto label_1062f476c;
          }
          goto label_1062f55fc;
        }
        v67 = (char (*)[16])*(unsigned long *)v72;
        v68 = (char (*)[16])*(unsigned long *)&v72[8];
        memcpy(&v25,&v73,0x10);
        memcpy(&v69,&v74,0x10);
        v70 = v75;
        v19[0] = *(unsigned int *)v3;
        v19[1] = *(unsigned int *)&v3[4];
        v19[3] = SUB164(*(unsigned __int128 *)v3,0xc);
        v19[2] = SUB164(*(unsigned __int128 *)v3,8);
        *(unsigned long *)*v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v19);
        v13[7][1] = 2;
      }
      else {
label_1062f476c:
        v20 = v37;
        (*(void *)a2[0x21])(v19,a1);
        if (v19[0] != -1) { // branch-flip
          v44 = *(unsigned long *)v41[2];
          ((unsigned long *)v41[8])[1] = ((unsigned long *)v41[1])[1];
          *(unsigned long *)v41[9] = v44;
          v44 = *(unsigned long *)v41[3];
          ((unsigned long *)v41[9])[1] = ((unsigned long *)v41[2])[1];
          *(unsigned long *)v41[10] = v44;
          v44 = *(unsigned long *)v41[4];
          ((unsigned long *)v41[10])[1] = ((unsigned long *)v41[3])[1];
          *(unsigned long *)v41[0xb] = v44;
          *(unsigned int *)&v5[4] = v19[3];
          *(unsigned int *)v5 = v19[2];
          *(unsigned long *)&v5[8] = (unsigned long)v67;
          *(unsigned int *)&v3[4] = v19[1];
          *(unsigned int *)v3 = v19[0];
          *(char (*)[16])((long)v41[7] + 8) = *(unsigned __int128 *)v5;
          *(unsigned long *)*v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v3);
          v13[7][1] = 2;
        }
        else {
          v59 = NULL;
          if (v19[2])
            v59 = (char (*)[16])&(*v67)[1];
          v45 = ((char (**)[16])*v12)[1];
          *(unsigned long *)&v6[8] = 0;
          *(unsigned long *)v6 = *(unsigned long *)&v4[8];
          *(unsigned __int128 *)v4 = *(unsigned __int128 *)v6 << 0x40;
          *(unsigned long *)&v3[8] = (unsigned long)&v45[v30];
          *(unsigned long *)v3 = (unsigned long)v45;
          *(unsigned long *)v72 = (long)v4;
          __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecyEINtB2_12SpecFromIteryINtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1k_3map3MapINtNtNtB1o_5slice4iter4IterINtNtB6_5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend14StorageBackendNtNtB1o_6marker4SendEL_EENCNvMs4_B3e_NtB3e_20TransactionalStorage36new_with_initialized_worker_backendss0_0EINtNtB1o_6result6ResultNtNtB1o_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorEEE9from_iterB3g_(v19,v3);
          v36 = (char (*)[16])CONCAT44(v19[1],v19[0]);
          v61 = *(unsigned long *)v4;
          if (*(unsigned long *)v4) { // branch-flip
            if (v36)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v19[3],v19[2]),(long)v36 << 3,8);
          }
          else {
            v18 = v67;
            v61 = CONCAT44(v19[3],v19[2]);
            if (v36 != (char (*)[16])0xffffffffffffffff) {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v38 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
              a4 = v45;
              v41 = v36;
              if (v38) {
                *(unsigned long *)&v50[8] = 1;
                *(unsigned long *)v50 = 1;
                *v38 = *(unsigned __int128 *)v50;
                *(unsigned long *)v38[8] = 2;
                *(unsigned long *)v38[0x10] = 0;
                *(unsigned long *)&v38[0x10][8] = 0;
                *(unsigned long *)v38[0x18] = 0;
                *(unsigned long *)&v38[0x18][8] = 0;
                v38[0x28] = ZEXT816(0);
                v38[0x29] = ZEXT816(0);
                v38[0x2a] = *(unsigned __int128 *)v50;
                v31 = *(long *)*v38;
                *(long *)*v38 = v31 + 1;
                if (v31 < 0) {
                  (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                  return;
                }
                v29 = v38;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v39 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
                if (v39) {
                  *(unsigned long *)&v51[8] = 1;
                  *(unsigned long *)v51 = 1;
                  *v39 = *(unsigned __int128 *)v51;
                  *(unsigned long *)v39[8] = 2;
                  *(unsigned long *)v39[0x10] = 0;
                  *(unsigned long *)&v39[0x10][8] = 0;
                  *(unsigned long *)v39[0x18] = 0;
                  *(unsigned long *)&v39[0x18][8] = 0;
                  v39[0x28] = ZEXT816(0);
                  v39[0x29] = ZEXT816(0);
                  v39[0x2a] = *(unsigned __int128 *)v51;
                  v31 = *(long *)*v39;
                  *(long *)*v39 = v31 + 1;
                  if (v31 < 0) {
                    (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                    return;
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v40 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
                  v46 = v39;
                  if (v40) {
                    *(unsigned long *)&v52[8] = 1;
                    *(unsigned long *)v52 = 1;
                    *v40 = *(unsigned __int128 *)v52;
                    ((int *)&v40[8])[0] = 2;
                    ((int *)&v40[8])[1] = 0;
                    ((int *)&v40[0x10])[0] = 0;
                    ((int *)&v40[0x10])[1] = 0;
                    ((int *)&v40[0x10])[2] = 0;
                    ((int *)&v40[0x10])[3] = 0;
                    ((int *)&v40[0x18])[0] = 0;
                    ((int *)&v40[0x18])[1] = 0;
                    ((int *)&v40[0x18])[2] = 0;
                    ((int *)&v40[0x18])[3] = 0;
                    v40[0x28] = ZEXT816(0);
                    v40[0x29] = ZEXT816(0);
                    v40[0x2a] = *(unsigned __int128 *)v52;
                    v31 = *(long *)*v40;
                    *(long *)*v40 = v31 + 1;
                    if (v31 < 0) {
                      (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                      return;
                    }
                    v34 = (*(void *)a2[0x9d])(a1);
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    a0 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
                    v16 = v19[1];
                    v14 = v19[0];
                    if (!a0) goto label_1062f55f0;
                    a3 = v21;
                    if (v20) { // branch-flip
                      v31 = *v20;
                      *v20 = v31 + 1;
                      if (v31 < 0) {
                        (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                        return;
                      }
                      v31 = *(long *)*v60;
                      *(long *)*v60 = v31 + 1;
                      v37 = v20;
                    }
                    else {
                      v31 = *(long *)*v60;
                      *(long *)*v60 = v31 + 1;
                      v37 = NULL;
                    }
                    if (v31 < 0) {
                      (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                      return;
                    }
                    v31 = *(long *)*v35;
                    *(long *)*v35 = v31 + 1;
                    if (v31 < 0) {
                      (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                      return;
                    }
                    v31 = *(long *)&v21[0x2a][8];
                    *(long *)&v21[0x2a][8] = v31 + 1;
                    if (0 <= v31) { // branch-flip
                      v31 = *(long *)*v21;
                      *(long *)*v21 = v31 + 1;
                      if (v31 < 0) {
                        (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                        return;
                      }
                      *(unsigned long *)&v3[8] = 0;
                      *(unsigned long *)v3 = (unsigned long)v38;
                      v19[0] = (int)v30; // branch-flip
                      v15 = v19[0];
                      v19[1] = (int)((unsigned long)v30 >> 0x20);
                      v17 = v19[1];
                      if (v30) {
                        v19[1] = 0;
                        v19[0] = 0;
                        v80 = v38;
                        v19[2] = v15;
                        v19[3] = v17;
                      }
                      else {
                        v19[0] = v14;
                        v19[1] = v16;
                        *(long *)v72 = v30;
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiveruEECs3D23YHuNlAj_7deltadb(v3);
                        v80 = NULL;
                      }
                      *(unsigned long *)&v7[8] = 0;
                      *(unsigned long *)v7 = *(unsigned long *)&v3[8];
                      *(unsigned __int128 *)v3 = *(unsigned __int128 *)v7 << 0x40;
                      *(unsigned long *)&v72[8] = 0;
                      *(unsigned long *)v72 = (long)v39;
                      *(unsigned long *)&v73[8] = 0;
                      *(unsigned long *)v73 = (unsigned long)a3;
                      *(unsigned long *)&v74[8] = (unsigned long)a2;
                      *(unsigned long *)v74 = (unsigned long)a1;
                      v75 = v35;
                      v77 = v40;
                      *(unsigned int *)&v2[4] = v19[1];
                      *(unsigned int *)v2 = v19[0];
                      *(unsigned int *)&v2[8] = v19[2];
                      *(unsigned int *)&v2[0xc] = v19[3];
                      v81 = NULL;
                      v88 = 0;
                      v76 = v60;
                      v78 = v59;
                      v79 = v37;
                      __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor15spawn_dedicatedNCNvNtCs3D23YHuNlAj_7deltadb7storage24spawn_transaction_workers_0NCB1m_0EB1q_(v4,v11,v3,0x10994e708);
                      *a0 = *(unsigned __int128 *)v4;
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
                      if (!v41) goto label_1062f55e4;
                      *(unsigned long *)&v53[8] = 1;
                      *(unsigned long *)v53 = 1;
                      *v41 = *(unsigned __int128 *)v53;
                      *(unsigned long *)v41[1] = 1;
                      *(char (**)[16])&v41[1][8] = a0;
                      *(unsigned long *)v41[2] = 1;
                      v28 = v41;
                      v63 = v39;
                      v64 = v40;
                      v65 = 0;
                      if (v30) { // branch-flip
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v42 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
                        a4 = v11;
                        v41 = v40;
                        if (v42) {
                          *(unsigned long *)&v54[8] = 1;
                          *(unsigned long *)v54 = 1;
                          *v42 = *(unsigned __int128 *)v54;
                          *(unsigned long *)v42[8] = 2;
                          *(unsigned long *)v42[0x10] = 0;
                          *(unsigned long *)&v42[0x10][8] = 0;
                          *(unsigned long *)v42[0x18] = 0;
                          *(unsigned long *)&v42[0x18][8] = 0;
                          v42[0x28] = ZEXT816(0);
                          v42[0x29] = ZEXT816(0);
                          v42[0x2a] = *(unsigned __int128 *)v54;
                          v31 = *(long *)*v42;
                          *(long *)*v42 = v31 + 1;
                          if (v31 < 0) {
                            (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                            return;
                          }
                          v27 = v42;
                          v66 = NULL;
                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                          v43 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
                          a4 = v42;
                          if (v43) {
                            *(unsigned long *)&v55[8] = 1;
                            *(unsigned long *)v55 = 1;
                            *v43 = *(unsigned __int128 *)v55;
                            ((int *)&v43[8])[0] = 2;
                            ((int *)&v43[8])[1] = 0;
                            ((int *)&v43[0x10])[0] = 0;
                            ((int *)&v43[0x10])[1] = 0;
                            ((int *)&v43[0x10])[2] = 0;
                            ((int *)&v43[0x10])[3] = 0;
                            ((int *)&v43[0x18])[0] = 0;
                            ((int *)&v43[0x18])[1] = 0;
                            ((int *)&v43[0x18])[2] = 0;
                            ((int *)&v43[0x18])[3] = 0;
                            v43[0x28] = ZEXT816(0);
                            v43[0x29] = ZEXT816(0);
                            v43[0x2a] = *(unsigned __int128 *)v55;
                            v31 = *(long *)*v43;
                            *(long *)*v43 = v31 + 1;
                            if (v31 < 0) {
                              (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                              return;
                            }
                            v26 = v43;
                            v59 = (char (*)[16])(v30 * 0x10);
                            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                            v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v59,8);
                            if (!v31) {
                              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v59); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                            }
                            a3 = NULL;
                            a2 = NULL;
                            v19[3] = (int)((unsigned long)v31 >> 0x20);
                            v19[2] = (int)v31;
                            a1 = (char (*)[16])((long)v18 << 3);
                            v67 = NULL;
                            v40 = (char (*)[16])0x1;
                            v31 = *(long *)*v12;
                            v19[0] = v15;
                            v19[1] = v17;
                            do {
                              v39 = (char (*)[16])((long)*a3 + (long)*v45);
                              a0 = *(char (**)[16])*v39;
                              v1 = *(unsigned long **)&(*v39)[8];
                              *(unsigned __int128 *)v47 = *v39;
                              if (!a1) {
                                if ((void *)*v1)
                                  (*(void *)*v1)(a0);
                                if (v1[1])
                                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,v1[1],v1[2]);
                                if (&v59[-1] != a3) {
                                  v37 = (long *)&v39[1][8];
                                  v32 = (unsigned long)((long)v59 + (0xfffffffffffffff0U - (long)a3)) >> 4;
                                  do {
                                    v33 = v37[-1];
                                    v39 = (char (*)[16])*v37;
                                    if (*(void **)*v39)
                                      (**(void **)*v39)(v33);
                                    if (*(long *)&(*v39)[8])
                                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,*(long *)&(*v39)[8],*(unsigned long *)v39[1]);
                                    v37 = &v37[2];
                                    v32 -= 1;
                                  } while (v32);
                                }
                                break;
                              }
                              v41 = *(char (**)[16])(v61 + (long)a2 * 8);
                              v33 = *(long *)&v27[0x2a][8];
                              *(long *)&v27[0x2a][8] = v33 + 1;
                              if (v33 < 0) goto label_1062f5578;
                              v33 = *(long *)*v27;
                              *(long *)*v27 = v33 + 1;
                              if (((v33 < 0) || (((v20 && (v33 = *v20, *v20 = v33 + 1, v33 < 0)) || (v33 = *(long *)*v60, *(long *)*v60 = v33 + 1, v33 < 0)))) || (v33 = *(long *)*v35, *(long *)*v35 = v33 + 1, v33 < 0)) {
                                (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                                return;
                              }
                              v33 = *(long *)&v21[0x2a][8];
                              *(long *)&v21[0x2a][8] = v33 + 1;
                              if (v33 < 0) goto label_1062f5578;
                              v33 = *(long *)*v21;
                              *(long *)*v21 = v33 + 1;
                              if (v33 < 0) {
                                (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                                return;
                              }
                              v33 = *(long *)v26[0x2a];
                              *(long *)v26[0x2a] = v33 + 1;
                              if (v33 < 0) goto label_1062f5578;
                              v33 = *(long *)*v26;
                              *(long *)*v26 = v33 + 1;
                              if (v33 < 0) {
                                (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                                return;
                              }
                              v33 = *(long *)v38[0x2a];
                              *(long *)v38[0x2a] = v33 + 1;
                              if (v33 < 0) goto label_1062f5578;
                              v33 = *(long *)*v38;
                              *(long *)*v38 = v33 + 1;
                              if (v33 < 0) {
                                (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                                return;
                              }
                              *(unsigned long *)&v3[8] = (unsigned long)a2;
                              *(unsigned long *)v3 = 1;
                              *(unsigned long *)&v72[8] = 0;
                              *(unsigned long *)v72 = (long)v27;
                              *(unsigned long *)&v73[8] = 0;
                              *(unsigned long *)v73 = (unsigned long)v21;
                              v75 = v35;
                              v77 = v26;
                              v79 = v20;
                              v80 = NULL;
                              v88 = 0;
                              memcpy(&v74,&v47,0x10);
                              v76 = v60;
                              v78 = v41;
                              v81 = v38;
                              __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor15spawn_dedicatedNCNvNtCs3D23YHuNlAj_7deltadb7storage24spawn_transaction_workers_0NCB1m_0EB1q_(v4,v11,v3,0x10994e708);
                              v39 = v67;
                              if (v67 == (char (*)[16])CONCAT44(v19[1],v19[0]))
                                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(v19);
                              *(char (*)[16])(CONCAT44(v19[3],v19[2]) + (long)v39 * 0x10) = *(unsigned __int128 *)v4;
                              v67 = (char (*)[16])&(*v39)[1];
                              a3 = &a3[1];
                              a1 = (char (*)[16])&a1[-1][8];
                              a2 = (unsigned long *)((long)a2 + 1);
                            } while (v59 != a3);
                            if (v31)
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v31 << 4,8);
                            if (v36)
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,(long)v36 << 3,8);
                            *(unsigned int *)&v3[4] = v19[1];
                            *(unsigned int *)v3 = v19[0];
                            *(unsigned int *)&v3[8] = v19[2];
                            *(unsigned int *)&v3[0xc] = v19[3];
                            *(unsigned long *)v72 = (long)v67;
                            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                            v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
                            if (v41) {
                              v46 = v26;
                              *(unsigned long *)&v56[8] = 1;
                              *(unsigned long *)v56 = 1;
                              *v41 = *(unsigned __int128 *)v56;
                              v41[1] = *(unsigned __int128 *)v3;
                              *(long *)v41[2] = *(unsigned long *)v72;
                              *(unsigned long *)&v4[8] = (unsigned long)v42;
                              *(unsigned long *)v4 = (unsigned long)v41;
                              *(unsigned long *)&v71[8] = 0;
                              *(unsigned long *)v71 = (unsigned long)v43;
                              LOAcquire();
                              v31 = *(long *)v26[0x2a];
                              *(long *)v26[0x2a] = v31 + -1;
                              LORelease();
                              if (v31 == 1) {
                                if (*(long *)v26[8]) { // branch-flip
                                  if (*(long *)v26[8] != 1) { // branch-flip
                                    LOAcquire();
                                    v32 = *(unsigned long *)v26[0x18];
                                    *(unsigned long *)v26[0x18] = v32 | 1;
                                    LORelease();
                                    v32 &= 1;
                                  }
                                  else {
                                    LOAcquire();
                                    v32 = *(unsigned long *)v26[0x18];
                                    *(unsigned long *)v26[0x18] = v32 | ((unsigned long *)v26[0x20])[1];
                                    LORelease();
                                    v32 = ((unsigned long *)v26[0x20])[1] & v32;
                                  }
                                  if (!v32) {
label_1062f5108:
                                    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v26[0x28]);
                                    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&((int *)v46[0x28])[2]);
                                    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v46[0x29]);
                                    __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&((int *)v46[0x29])[2]);
                                  }
                                }
                                else {
                                  LOAcquire();
                                  v32 = *(unsigned long *)((long)v26[8] + 8);
                                  *(unsigned long *)((long)v26[8] + 8) = v32 | 4;
                                  LORelease();
                                  if (!((unsigned int)v32 >> 2 & 1)) goto label_1062f5108;
                                }
                              }
                              v31 = *(long *)*v26;
                              *(long *)*v26 = v31 + -1;
                              LORelease();
                              if (v31 == 1) {
                                DataMemoryBarrier(2,1);
                                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCs2o84c17iHwJ_13async_channel7ChannelINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtB7_6string6StringEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v26);
                              }
                              v41 = v27;
                              LOAcquire();
                              v31 = *(long *)&v27[0x2a][8];
                              *(long *)&v27[0x2a][8] = v31 + -1;
                              LORelease();
                              if (v31 == 1) {
                                if (*(long *)v27[8] != 2) { // branch-flip
                                  if (*(long *)v27[8] == 1) {
                                    LOAcquire();
                                    v32 = *(unsigned long *)v27[0x18];
                                    *(unsigned long *)v27[0x18] = v32 | *(unsigned long *)&v27[0x20][8];
                                    LORelease();
                                    v32 = *(unsigned long *)&v27[0x20][8] & v32;
                                    goto label_1062f5198;
                                  }
                                  LOAcquire();
                                  v32 = *(unsigned long *)&v27[8][8];
                                  *(unsigned long *)&v27[8][8] = v32 | 4;
                                  LORelease();
                                  if ((unsigned int)v32 >> 2 & 1) goto label_1062f51bc;
                                }
                                else {
                                  LOAcquire();
                                  v32 = *(unsigned long *)v27[0x18];
                                  *(unsigned long *)v27[0x18] = v32 | 1;
                                  LORelease();
                                  v32 &= 1;
label_1062f5198:
                                  if (v32) goto label_1062f51bc;
                                }
                                __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v27[0x28]);
                                __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x28][8]);
                                __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x29]);
                                __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x29][8]);
                              }
label_1062f51bc:
                              v31 = *(long *)*v27;
                              *(long *)*v27 = v31 + -1;
                              LORelease();
                              if (v31 == 1) {
                                DataMemoryBarrier(2,1);
                                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCs2o84c17iHwJ_13async_channel7ChannelINtNtCs5IxHEF41lnq_15futures_channel7oneshot8ReceiverNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEE9drop_slowB2f_(&v27);
                              }
                              a4 = v66;
                              if (v66) {
                                __RNvXs0_NvCshVqfctqd8ce_14event_listener1__INtB7_13InnerListeneruINtNtCshxvaOLs88l5_5alloc4sync3ArcINtB7_5InneruEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v66);
                                v37 = *(long **)a4[3];
                                v31 = *v37;
                                *v37 = v31 + -1;
                                LORelease();
                                if (v31 == 1) {
                                  DataMemoryBarrier(2,1);
                                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCshVqfctqd8ce_14event_listener5InneruEE9drop_slowCsknDSj2gI8Pz_4gpui(&a4[3]);
                                }
                                if ((*(long *)*a4) && (((char *)*a4)[8] == '\x02')) {
                                  if (*(long *)a4[1]) // branch-flip
                                    (**(void **)(*(long *)a4[1] + 0x18))(*(unsigned long *)&a4[1][8]);
                                  else {
                                    v31 = **(long **)&a4[1][8];
                                    **(long **)&a4[1][8] = v31 + -1;
                                    LORelease();
                                    if (v31 == 1) {
                                      DataMemoryBarrier(2,1);
                                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6ZByqZAfSof_7parking5InnerE9drop_slowCseGWjvoPCZLi_12futures_lite(&a4[1][8]);
                                    }
                                  }
                                }
                                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,0x38,8);
                              }
                              v60 = v23;
                              v41 = NULL;
                              if (*(unsigned long *)v4)
                                v41 = &v4;
                              goto label_1062f52a4;
                            }
                            goto label_1062f55e4;
                          }
                        }
                      }
                      else {
                        v41 = NULL;
                        *(unsigned long *)&v8[8] = 0;
                        *(unsigned long *)v8 = *(unsigned long *)&v4[8];
                        *(unsigned __int128 *)v4 = *(unsigned __int128 *)v8 << 0x40;
                        a4 = v11;
label_1062f52a4:
                        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                        v35 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x300,0x80);
                        v46 = v39;
                        a3 = v12;
                        if (v35) {
                          *(unsigned long *)&v57[8] = 1;
                          *(unsigned long *)v57 = 1;
                          *v35 = *(unsigned __int128 *)v57;
                          *(unsigned long *)v35[8] = 2;
                          *(unsigned long *)v35[0x10] = 0;
                          *(unsigned long *)&v35[0x10][8] = 0;
                          *(unsigned long *)v35[0x18] = 0;
                          *(unsigned long *)&v35[0x18][8] = 0;
                          v35[0x28] = ZEXT816(0);
                          v35[0x29] = ZEXT816(0);
                          v35[0x2a] = *(unsigned __int128 *)v57;
                          v31 = *(long *)*v35;
                          *(long *)*v35 = v31 + 1;
                          if (v31 < 0) {
                            (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                            return;
                          }
                          v19[1] = 0;
                          v19[0] = 1;
                          v19[3] = (int)((unsigned long)&v28 >> 0x20);
                          v19[2] = (int)&v28;
                          v67 = (char (*)[16])0x1;
                          v68 = v41;
                          __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecTINtCs2o84c17iHwJ_13async_channel8ReceiverINtNtCs8Mbv00yxnRz_4core6result6ResultuNtNtB8_6string6StringEEjEEINtB4_18SpecFromIterNestedB13_INtNtNtNtB1O_4iter8adapters3map3MapINtNtB3l_5chain5ChainINtNtNtB3n_7sources4once4OnceRNtNtCs3D23YHuNlAj_7deltadb7storage18TransactionWorkersEINtNtB1O_6option4IterB4E_EENCNvMs4_B4G_NtB4G_20TransactionalStorage36new_with_initialized_worker_backendss1_0EE9from_iterB4I_(v3,v19);
                          *(unsigned long *)&v72[8] = (unsigned long)v35;
                          *(unsigned long *)&v9[8] = 0;
                          *(unsigned long *)v9 = *(unsigned long *)&v73[8];
                          *(unsigned __int128 *)v73 = *(unsigned __int128 *)v9 << 0x40;
                          v76 = (char (*)[16])((unsigned long)v76 & 0xffffffffffffff00);
                          __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(v19,v11,2);
                          v58 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
                          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                          v41 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8);
                          if (!v41) {
                            __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort();
                            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v59);
                          }
                          *(unsigned long *)v41[4] = CONCAT44(v19[1],v19[0]);
                          *(unsigned long *)&v41[4][8] = CONCAT44(v19[3],v19[2]);
                          *(char (**)[16])&v41[0xd][8] = v81;
                          *(unsigned long *)v41[0xe] = v82;
                          *(unsigned long *)&v41[0xe][8] = v83;
                          *(unsigned long *)v41[0xf] = v84;
                          *(unsigned long *)&v41[0xf][8] = v85;
                          *(unsigned long *)v41[0x10] = v86;
                          *(char (**)[16])&v41[9][8] = v75;
                          *(char (**)[16])v41[10] = v76;
                          *(char (**)[16])&v41[10][8] = v77;
                          *(char (**)[16])v41[0xb] = v78;
                          *(long **)&v41[0xb][8] = v79;
                          *(char (**)[16])v41[0xc] = v80;
                          *(unsigned long *)&v41[0xc][8] = *(unsigned long *)v2;
                          *(unsigned long *)v41[0xd] = *(unsigned long *)&v2[8];
                          *(unsigned long *)&v41[5][8] = *(unsigned long *)v3;
                          *(unsigned long *)v41[6] = *(unsigned long *)&v3[8];
                          *(long *)&v41[6][8] = *(unsigned long *)v72;
                          *(unsigned long *)v41[7] = *(unsigned long *)&v72[8];
                          *(char (*)[16])&v41[7][8] = *(unsigned __int128 *)v73;
                          *(unsigned long *)*v41 = 0x109943990;
                          ((unsigned long *)*v41)[1] = 0x111;
                          *(unsigned long *)v41[1] = 0;
                          v41[2][0] = 0;
                          *(unsigned long *)&v41[2][8] = 0x10994e100;
                          *(long *)v41[3] = SUB128(v58,0);
                          *(int *)&v41[3][8] = SUB124(v58,8);
                          *(char (**)[16])v41[5] = v67;
                          *(unsigned long *)&v41[0x10][8] = v87;
                          *(char (*)[16])&v41[8][8] = *(unsigned __int128 *)v74;
                          __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECs3D23YHuNlAj_7deltadb(v41,0);
                          v27 = (char (*)[16])CONCAT71(SUB87(v27,1),1);
                          v66 = v41;
                          __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs3D23YHuNlAj_7deltadb(&v27);
                          v41 = v29;
                          v19[3] = SUB164(*(unsigned __int128 *)v4,0xc);
                          v19[2] = SUB164(*(unsigned __int128 *)v4,8);
                          v19[1] = SUB164(*(unsigned __int128 *)v4,4);
                          v19[0] = SUB164(*(unsigned __int128 *)v4,0);
                          v67 = (char (*)[16])*(unsigned long *)v71;
                          v68 = (char (*)[16])*(unsigned long *)&v71[8];
                          v37 = *(long **)*v11;
                          v31 = *v37;
                          *v37 = v31 + 1;
                          if (v31 < 0) {
                            (*(void *)SoftwareBreakpoint(1,0x1062f560c))();
                            return;
                          }
                          v44 = ((unsigned long *)*v11)[1];
                          *(unsigned long *)&v73[8] = (unsigned long)v63;
                          *(unsigned long *)v73 = (unsigned long)v28;
                          *(unsigned long *)&v74[8] = v65;
                          *(unsigned long *)v74 = (unsigned long)v64;
                          memcpy(&v3,&v4,0x10);
                          memcpy(&v72,&v71,0x10);
                          *v13 = *(unsigned __int128 *)v4;
                          v13[1] = *(unsigned __int128 *)v71;
                          v13[2] = *(unsigned __int128 *)v73;
                          v13[3] = *(unsigned __int128 *)v74;
                          *(long **)v13[4] = v37;
                          *(unsigned long *)&v13[4][8] = v44;
                          *(char (**)[16])v13[5] = v60;
                          *(char (**)[16])&v13[5][8] = v24;
                          *(char (**)[16])v13[6] = v35;
                          *(char (**)[16])&v13[6][8] = v22;
                          v13[7][0] = v34;
                          v13[7][1] = (char)v10;
                          LOAcquire();
                          v31 = *(long *)v29[0x2a];
                          *(long *)v29[0x2a] = v31 + -1;
                          LORelease();
                          if (v31 == 1) {
                            if (*(long *)v29[8] != 2) { // branch-flip
                              if (*(long *)v29[8] == 1) {
                                LOAcquire();
                                v32 = *(unsigned long *)v29[0x18];
                                *(unsigned long *)v29[0x18] = v32 | *(unsigned long *)&v29[0x20][8];
                                LORelease();
                                v32 = *(unsigned long *)&v29[0x20][8] & v32;
                                goto label_1062f5490;
                              }
                              LOAcquire();
                              v32 = *(unsigned long *)&v29[8][8];
                              *(unsigned long *)&v29[8][8] = v32 | 4;
                              LORelease();
                              if ((unsigned int)v32 >> 2 & 1) goto label_1062f54b4;
                            }
                            else {
                              LOAcquire();
                              v32 = *(unsigned long *)v29[0x18];
                              *(unsigned long *)v29[0x18] = v32 | 1;
                              LORelease();
                              v32 &= 1;
label_1062f5490:
                              if (v32) goto label_1062f54b4;
                            }
                            __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v29[0x28]);
                            __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x28][8]);
                            __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x29]);
                            __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x29][8]);
                          }
label_1062f54b4:
                          v31 = *(long *)*v29;
                          *(long *)*v29 = v31 + -1;
                          LORelease();
                          if (v31 == 1) {
                            DataMemoryBarrier(2,1);
                            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCs2o84c17iHwJ_13async_channel7ChanneluEE9drop_slowCsknDSj2gI8Pz_4gpui(&v29);
                          }
                          if (v30) {
                            if (v20) {
                              v30 = *v20;
                              *v20 = v30 + -1;
                              LORelease();
                              if (v30 == 1) {
                                DataMemoryBarrier(2,1);
                                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockNtNtCs3D23YHuNlAj_7deltadb7storage26StorageInvalidationJournalEE9drop_slowB2h_(&v20);
                              }
                            }
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiveruEECs3D23YHuNlAj_7deltadb(&v21);
                            return;
                          }
                          if (v36)
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,(long)v36 << 3,8);
                          if (v20) {
                            v30 = *v20;
                            *v20 = v30 + -1;
                            LORelease();
                            if (v30 == 1) {
                              DataMemoryBarrier(2,1);
                              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockNtNtCs3D23YHuNlAj_7deltadb7storage26StorageInvalidationJournalEE9drop_slowB2h_(&v20);
                            }
                          }
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiveruEECs3D23YHuNlAj_7deltadb(&v21);
                          if (!*(long *)*v12)
                            return;
                          v30 = *(long *)*v12 << 4;
                          v44 = 8;
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v30,v44); // return-dupe
                          return;
                        }
                      }
                    }
                    else {
label_1062f5578:
                      __RNvNtCs82bWklYMk3w_3std7process5abort();
                      a4 = v11;
                      v41 = v40;
                      v46 = v39;
                    }
                  }
                }
              }
label_1062f557c:
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x80,0x300);
              goto label_1062f5588;
            }
          }
          *(long *)*v13 = v61;
          v13[7][1] = 2;
        }
        if (v20) {
          v31 = *v20;
          *v20 = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockNtNtCs3D23YHuNlAj_7deltadb7storage26StorageInvalidationJournalEE9drop_slowB2h_(&v20);
          }
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs2o84c17iHwJ_13async_channel8ReceiveruEECs3D23YHuNlAj_7deltadb(&v21);
      v41 = v22;
      LOAcquire();
      v31 = *(long *)v22[0x2a];
      *(long *)v22[0x2a] = v31 + -1;
      LORelease();
      if (v31 == 1) {
        if (*(long *)v22[8] != 2) { // branch-flip
          if (*(long *)v22[8] == 1) {
            LOAcquire();
            v32 = *(unsigned long *)v22[0x18];
            *(unsigned long *)v22[0x18] = v32 | *(unsigned long *)&v22[0x20][8];
            LORelease();
            v32 = *(unsigned long *)&v22[0x20][8] & v32;
            goto label_1062f49dc;
          }
          LOAcquire();
          v32 = *(unsigned long *)&v22[8][8];
          *(unsigned long *)&v22[8][8] = v32 | 4;
          LORelease();
          if ((unsigned int)v32 >> 2 & 1) goto label_1062f4a00;
        }
        else {
          LOAcquire();
          v32 = *(unsigned long *)v22[0x18];
          *(unsigned long *)v22[0x18] = v32 | 1;
          LORelease();
          v32 &= 1;
label_1062f49dc:
          if (v32) goto label_1062f4a00;
        }
        __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v22[0x28]);
        __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x28][8]);
        __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x29]);
        __RINvMs5_CshVqfctqd8ce_14event_listenerNtB6_5Event6notifyjECs3D23YHuNlAj_7deltadb(&v41[0x29][8]);
      }
label_1062f4a00:
      v31 = *(long *)*v22;
      *(long *)*v22 = v31 + -1;
      LORelease();
      if (v31 != 1) { // branch-flip
        v31 = *(long *)*v24;
        *(long *)*v24 = v31 + -1;
        LORelease();
        if (v31 != 1) goto label_1062f4a2c;
label_1062f4a64:
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb7storage15StorageCountersE9drop_slowBK_(&v24);
        v31 = *(long *)*v23;
        *(long *)*v23 = v31 + -1;
        LORelease();
        if (v31 == 1) goto label_1062f4a3c;
label_1062f4a80:
        v31 = ((long *)*v12)[1];
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtCs2o84c17iHwJ_13async_channel7ChanneluEE9drop_slowCsknDSj2gI8Pz_4gpui(&v22);
        v31 = *(long *)*v24;
        *(long *)*v24 = v31 + -1;
        LORelease();
        if (v31 == 1) goto label_1062f4a64;
label_1062f4a2c:
        v31 = *(long *)*v23;
        *(long *)*v23 = v31 + -1;
        LORelease();
        if (v31 != 1) goto label_1062f4a80;
label_1062f4a3c:
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicbEE9drop_slowCs8EAXO0pmA5V_6ignore(&v23);
        v31 = ((long *)*v12)[1];
      }
      if (v30) {
        v37 = (long *)(v31 + 8);
        do {
          v33 = v37[-1];
          v1 = (unsigned long *)*v37;
          if ((void *)*v1)
            (*(void *)*v1)(v33);
          if (v1[1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v1[1],v1[2]);
          v37 = &v37[2];
          v30 -= 1;
        } while (v30);
      }
      if (*(long *)*v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,*(long *)*v12 << 4,8);
      if ((void *)*a2)
        (*(void *)*a2)(a1);
      v30 = a2[1];
      if (!v30)
        return;
      v44 = a2[2];
      v45 = a1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v30,v44);
      return;
    }
label_1062f5588:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80);
label_1062f5594:
    v19[0] = CONCAT31(SUB43(v19[0],1),1);
    *(unsigned long *)v3 = (unsigned long)v41;
    __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(0x1099f75b8,0,v3,0x10994c9b8,0x10994e770);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v60 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    v10 = v46;
    v11 = a4;
    v12 = a3;
    v13 = a0;
  }
}
