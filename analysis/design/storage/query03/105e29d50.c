// Generated c pseudocode; not original source.
// Address: 0x105e29d50; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection3new(unsigned long *a0,unsigned long *a1)
{
  unsigned char v1; // stack - 0xe8 | w21
  unsigned long v2; // d0 | d1 | stack - 0x180 | stack - 0xf0 | x9
  unsigned long v3; // stack - 0xf0 | x8 | x9
  char v4 [8]; // stack - 0x50
  unsigned long v5; // stack - 0x68 | stack - 0xf0 | x8 | x9
  unsigned long v6; // d0 | q0 | q1 | stack - 0x178
  bool v7; // tmpzr | w22 | zr
  long v8; // x9
  unsigned long v9; // x0 | x21
  unsigned long v10; // d0 | d1 | q0 | stack - 0x170 | stack - 0xe0
  long *v11; // d0 | q0 | q1 | stack - 0x168 | stack - 0xd8
  char v12 [16]; // d0 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0xc8 | stack - 0xd0
  unsigned long v13; // d1 | q0 | stack - 0x150 | stack - 0xc0
  unsigned long v14; // q1 | stack - 0x148
  unsigned long v15; // d0 | d1 | stack - 0x140
  unsigned long v16; // d0 | q0 | q1 | stack - 0x138 | stack - 0xa8
  unsigned long v17; // d0 | d1 | q0 | stack - 0x130 | stack - 0xa0
  unsigned long v18; // d0 | q0 | q1 | stack - 0x128 | stack - 0x98
  unsigned long v19; // d0 | q0 | stack - 0x120 | stack - 0x90
  unsigned long v20; // d0 | q0 | stack - 0x118 | stack - 0x88
  char v21; // stack - 0x110 | stack - 0x80 | w8
  undefined7 v22; // stack - 0x10f | stack - 0x7f
  unsigned int v23; // stack - 0x108
  unsigned int v24; // stack - 0x104 | w0
  char v25; // stack - 0x100
  char v26; // stack - 0x6f | stack - 0xff | w8
  unsigned int v27; // stack - 0x6e | stack - 0xfe | w11
  unsigned short v28; // stack - 0x6a | stack - 0xfa | w12
  unsigned char v29; // stack - 0xe8 | w21
  undefined7 v30; // stack - 0xe7
  unsigned long v31; // q0 | stack - 0xe0
  long *v32; // d0 | stack - 0x50 | stack - 0xd8 | x8
  unsigned long v33; // q0 | stack - 0x160 | stack - 0xd0 | x10
  unsigned long v34; // d0 | stack - 0x158 | stack - 0xc8
  unsigned long v35; // q0 | stack - 0xc0
  char v36 [16]; // q0 | stack - 0x148 | stack - 0xb8
  unsigned long v37; // d0 | stack - 0xa8
  unsigned long v38; // q0 | stack - 0xa0
  unsigned long v39; // d0 | stack - 0x98
  unsigned long v40; // q0 | stack - 0x90
  unsigned long v41; // d0 | stack - 0x88
  char v42; // stack - 0x80
  undefined7 v43; // stack - 0x7f
  char v44; // stack - 0x108 | stack - 0x78
  unsigned long v45; // q0 | stack - 0x107 | stack - 0x77
  char v46; // stack - 0x6f | w8
  unsigned int v47; // stack - 0x6e | w11
  unsigned short v48; // stack - 0x6a | w12
  unsigned long v49; // stack - 0x60 | x8
  unsigned long v50; // stack - 0x48 | stack - 0xd0 | x10
  
  v9 = *a1;
  if (0x7fffffffffffffff <= v9)
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10993c118); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *a1 = v9 + 1;
  __RINvMs_NtCsbMU4bRriP2c_8rusqlite16inner_connectionNtB5_15InnerConnection11db_readonlyReECs3D23YHuNlAj_7deltadb(&v3,&a1[1],"main",4);
  v1 = v29;
  *a1 = v9;
  v7 = v3 == 0xffffffffffffffff;
  if (!v7)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsbMU4bRriP2c_8rusqlite5error5ErrorECs3D23YHuNlAj_7deltadb(&v3);
  v15 = a1[8];
  v16 = a1[9];
  v17 = a1[10];
  v18 = a1[0xb];
  v19 = a1[0xc];
  v20 = a1[0xd];
  v2 = *a1;
  v6 = a1[1];
  v10 = a1[2];
  v11 = a1[3];
  *(unsigned __int128 *)v12 = *(char (*)[16])&a1[4];
  v14 = SUB168(*(char (*)[16])&a1[6],8);
  v13 = SUB168(*(char (*)[16])&a1[6],0);
  v9 = __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection15wrap_connection(&v3,&v2,v7 & v1);
  if (v46 != '\x02') { // branch-flip
    v16 = v37;
    v17 = v38;
    v18 = v39;
    v19 = v40;
    v20 = v41;
    v21 = v42;
    v22 = v43;
    v25 = (char)((unsigned long)v45 >> 0x38);
    v24 = (unsigned long)v45 >> 0x18;
    v23._1_3_ = (undefined3)v45;
    v23 = CONCAT31(SUB43(v23,1),v44);
    v6 = CONCAT71(v30,v29);
    v10 = v31;
    v11 = v32;
    *(unsigned long *)&v12[8] = v34;
    *(unsigned long *)v12 = v33;
    v13 = v35;
    v15 = SUB168(v36,8);
    v14 = SUB168(v36,0);
    v28 = v48;
    v27 = v47;
    v2 = v3;
    v26 = v46;
    __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e40ec,0x20,8,0,0);
    v49 = CONCAT71(v30,v29);
    if (v3 != 0xffffffffffffffff) {
      v50 = v33;
      v5 = v3;
      v8 = *v32;
      *v32 = v8 + -1;
      if (!(v8 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
      if (v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
      __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e410c,0x19,8,0,0);
      v49 = CONCAT71(v30,v29);
      if (v3 != 0xffffffffffffffff) {
        v50 = v33;
        v5 = v3;
        v8 = *v32;
        *v32 = v8 + -1;
        if (!(v8 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
        if (v5)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e4125,0x1b,8,0,0);
        v49 = CONCAT71(v30,v29);
        if (v3 != 0xffffffffffffffff) {
          v50 = v33;
          v5 = v3;
          v8 = *v32;
          *v32 = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
          if (v5)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
          __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e4140,0x1a,8,0,0);
          v49 = CONCAT71(v30,v29);
          if (v3 != 0xffffffffffffffff) {
            v50 = v33;
            v5 = v3;
            v8 = *v32;
            *v32 = v8 + -1;
            if (!(v8 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
            if (v5)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
            __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e415a,0x1a,8,0,0);
            v49 = CONCAT71(v30,v29);
            if (v3 != 0xffffffffffffffff) {
              v50 = v33;
              v5 = v3;
              v8 = *v32;
              *v32 = v8 + -1;
              if (!(v8 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
              if (v5)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
              __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e4174,0x19,8,0,0);
              v49 = CONCAT71(v30,v29);
              if (v3 != 0xffffffffffffffff) {
                v50 = v33;
                v5 = v3;
                v8 = *v32;
                *v32 = v8 + -1;
                if (!(v8 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
                __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
                if (v5)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
                __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,&v2,0x1091e418d,0x21,8,0,0);
                v49 = CONCAT71(v30,v29);
                if (v3 != 0xffffffffffffffff) {
                  v50 = v33;
                  v5 = v3;
                  v8 = *v32;
                  *v32 = v8 + -1;
                  if (!(v8 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
                  v9 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
                  if (v5)
                    v9 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v5 * 0x28,8);
                  a0[0xc] = v19;
                  a0[0xd] = v20;
                  a0[0xe] = CONCAT71(v22,v21);
                  a0[0xf] = CONCAT44(v24,v23);
                  a0[0x10] = CONCAT26(v28,CONCAT42(v27,CONCAT11(v26,v25)));
                  a0[4] = *(unsigned long *)v12;
                  a0[5] = *(unsigned long *)&v12[8];
                  a0[6] = v13;
                  a0[7] = v14;
                  a0[8] = v15;
                  a0[9] = v16;
                  a0[10] = v17;
                  a0[0xb] = v18;
                  *a0 = v2;
                  a0[1] = v6;
                  a0[2] = v10;
                  a0[3] = (unsigned long)v11;
                  return v9;
                }
              }
            }
          }
        }
      }
    }
    *a0 = v49;
    ((char *)a0)[0x81] = 2;
    if (v21 != '\xff')
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsbMU4bRriP2c_8rusqlite10ConnectionECs3D23YHuNlAj_7deltadb(&v6);
    v9 = v24;
    if (v24 != 0xffffffff)
      return (unsigned int)close(v24);
  }
  else {
    *a0 = v3;
    ((char *)a0)[0x81] = 2;
  }
  return v9;
}
