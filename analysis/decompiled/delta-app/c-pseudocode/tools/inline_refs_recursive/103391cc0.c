// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::inline_refs_recursive
// Address: 0x103391cc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(char (*a0)[16],long a1,long a2,long *a3) // early-return x2
{
  void *v1; // x26
  char v2 [16]; // q0 | stack - 0x1e0
  char v3 [16]; // d0 | q1 | stack - 0x170 | stack - 0x1af | stack - 0x1b0 | stack - 0x1b8 | stack - 0xc0 | w8 | x8
  char v4 [16]; // stack - 0xf8 | x1:x0
  unsigned long v5; // d1 | ram 0x109699e18
  unsigned long v6; // q1 | ram 0x109699e20
  unsigned long v7; // stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | x24
  char v8; // stack - 0x1b0 | w8
  long v9; // stack - 0x1b8 | x8
  char v10 [24]; // stack - 0x120
  undefined16 v11 [4]; // q0 | stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | w8 | x24
  long *v12; // stack - 0x108 | stack - 0x1d8 | x0 | x25
  long v13; // d0 | stack - 0x170 | stack - 0xb8 | x8
  unsigned long v14; // stack - 0x1c8 | x11
  long v15; // x0 | x1 | x21 | x25 | x8
  void *v16; // x0
  long *v17; // stack - 0x1d8 | x0 | x21 | x8
  unsigned long *v18; // x0 | x27 | x8
  long v19; // x8
  char (*v20)[16]; // x8
  unsigned long v21; // stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | x1 | x24 | x8 | x9
  long v22; // x1 | x9
  long v23; // x0 | x19 | x22 | x23 | x28
  long v24; // x0 | x1 | x19 | x2 | x20 | x21 | x22 | x23 | x24 | x25 | x8
  unsigned long v25; // x23
  unsigned long v26; // q0 | ram 0x109699e10 | x27
  long *v27; // stack - 0x108 | stack - 0x1d8 | x0 | x25 | x8
  unsigned long v28; // stack - 0x100 | stack - 0x1d0 | stack - 0x1e0 | x24 | x9
  unsigned long v29; // stack - 0x1c0 | x10
  undefined7 v30; // stack - 0x1af
  unsigned long v31; // q0 | stack - 0x1a8
  unsigned long v32; // stack - 0x1a0
  unsigned long v33; // d0 | stack - 0x198
  unsigned long v34; // q0 | stack - 0x190
  unsigned long v35; // d1 | stack - 0x188
  unsigned long v36; // q1 | stack - 0x180
  unsigned long v37; // stack - 0x178 | x8
  unsigned long v38; // q0 | stack - 0x168 | stack - 0xb0
  unsigned long v39; // d1 | stack - 0x160 | stack - 0xa8
  unsigned long v40; // q1 | stack - 0x158 | stack - 0xa0
  unsigned long v41; // stack - 0x130 | stack - 0x78 | x8
  char v42 [16]; // d1 | q0 | stack - 0x160 | stack - 0x168 | stack - 0x1a0 | stack - 0x1a8 | stack - 0xb0
  unsigned long v43; // d0 | q1 | stack - 0x158 | stack - 0x198 | stack - 0xa0
  unsigned long v44; // q0 | stack - 0x190 | stack - 0x98
  unsigned long v45; // d1 | stack - 0x188 | stack - 0x90
  unsigned long v46; // q1 | stack - 0x180 | stack - 0x88
  unsigned long v47; // stack - 0x178 | stack - 0x80 | x8
  unsigned long v48; // stack - 0x130 | stack - 0x78 | x8
  
  v21 = *(unsigned long *)*a0 ^ 0x8000000000000000;
  if (0 <= (long)*(unsigned long *)*a0)
    v21 = 5;
  if (v21 != 5) {
    if (v21 != 4)
      return 0;
    if (*(long *)&a0[1][8]) {
      v23 = *(long *)a0[1];
      v24 = *(long *)&a0[1][8] * 0x48;
      do {
        v15 = __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(v23,a1,a2,a3);
        if (v15)
          return v15;
        v23 += 0x48;
        v24 -= 0x48;
      } while (v24);
      return 0;
    }
    return 0;
  }
  *(unsigned __int128 *)v4 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofeECsjRfj4QlNGuc_5tools(a0,"$ref",4);
  v21 = SUB168(*(unsigned __int128 *)v4,8);
  if (SUB168(*(unsigned __int128 *)v4,0) != 1) {
    if (!*(long *)a0[1])
      return 0;
    v23 = ((long *)*a0)[1];
    v24 = v23 + *(long *)a0[1] * 0x68;
label_103391e94:
    do {
      v15 = __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(v23 + 0x18,a1,a2,a3);
      if (v15)
        return v15;
      v23 += 0x68;
    } while (v23 != v24);
    return 0;
  }
  v25 = *(unsigned long *)a0[1];
  if (v25 <= v21)
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v21,v25,0x10968fe20); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v23 = ((long *)*a0)[1];
  v24 = v23 + v21 * 0x68;
  if (*(long *)(v24 + 0x18) != -0x7ffffffffffffffd) {
    v24 = v23 + v25 * 0x68;
    goto label_103391e94;
  }
  v1 = *(void **)(v24 + 0x28);
  v21 = *(unsigned long *)(v24 + 0x30);
  if (a3[2]) {
    v24 = a3[2] * 0x18;
    v18 = (unsigned long *)(a3[1] + 0x10);
    do {
      if ((*v18 == v21) && (v16 = (void *)v18[-1], !memcmp(v16,v1,v21))) {
        v17 = (long *)(*dat_1099fcff8)();
        if (*(char *)&v17[2] != '\x01') { // branch-flip
          *(unsigned __int128 *)v4 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v15 = SUB168(*(unsigned __int128 *)v4,8);
          v24 = SUB168(*(unsigned __int128 *)v4,0);
          *(char *)&v17[2] = 1;
          *v17 = v24 + 1;
          v17[1] = v15;
          v22 = *(long *)a0[2];
        }
        else {
          v24 = *v17;
          v15 = v17[1];
          *v17 = v24 + 1;
          v22 = *(long *)a0[2];
        }
        if (v22) {
          v19 = v22 * 8 + 8;
          v22 = v22 + v19 + 9;
          if (v22) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)&a0[1][8] - v19,v22,8);
            v23 = ((long *)*a0)[1];
            v25 = *(unsigned long *)a0[1];
          }
        }
        if (v25) {
          v23 += 0x18;
          do {
            if (*(long *)(v23 + -0x18))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v23 + -0x10),*(long *)(v23 + -0x18),1);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v23);
            v23 += 0x68;
            v25 -= 1;
          } while (v25);
        }
        if (*(long *)*a0)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*a0)[1],*(long *)*a0 * 0x68,8);
        *(unsigned long *)*a0 = 0;
        ((unsigned long *)*a0)[1] = 8;
        *(unsigned long *)a0[1] = 0;
        v6 = dat_109699e20;
        v5 = dat_109699e18;
        v26 = dat_109699e10;
        *(unsigned long *)&a0[1][8] = dat_109699e08;
        *(unsigned long *)a0[2] = v26;
        *(unsigned long *)&a0[2][8] = v5;
        *(unsigned long *)a0[3] = v6;
        *(long *)&a0[3][8] = v24;
        *(long *)a0[4] = v15;
        return 0;
      }
      v18 = &v18[3];
      v24 -= 0x18;
    } while (v24);
  }
  if (0 <= (long)v21) goto label_103391ef0;
  v26 = 0;
  do {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v26,v21);
label_103391ef0:
    if (!v21) {
      v7 = 0;
      v27 = (long *)0x1;
      v28 = 0;
      v12 = (long *)0x1;
      *(unsigned long *)&v4[8] = 0;
      *(unsigned long *)v4 = *(unsigned long *)&v11[0][8];
      *(unsigned __int128 *)v11[0] = *(unsigned __int128 *)v4 << 0x40;
      goto label_103392314;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 1;
    v27 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,1);
  } while (!v27);
  memcpy(v27,v1,v21);
  v12 = v27;
  *(unsigned long *)v11[0] = v21;
  v7 = v21;
  v28 = v21;
  if (8 <= v21) { // branch-flip
    if (*v27 != 0x2f73666564242f23) { // branch-flip
      if ((v21 <= 0xd) || (*v27 != 0x696e696665642f23 || *(long *)((long)v27 + 6) != 0x2f736e6f6974696e)) goto label_103392314;
      v15 = -0xe;
      v29 = 0xb;
      v22 = 0xe;
      v14 = 0x107e8f167;
      v24 = a2;
    }
    else {
      v15 = -8;
      v29 = 5;
      v22 = 8;
      v14 = 0x107e8f162;
      v24 = a1;
    }
    if ((v24) && (v18 = (unsigned long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into((long)v27 + v22,v15 + v21,v24), v18)) {
      v21 = *v18 ^ 0x8000000000000000;
      if (0 <= (long)*v18)
        v21 = 5;
      if (3 <= (long)v21) { // branch-flip
        if (v21 != 3) { // branch-flip
          if (v21 != 4) { // branch-flip
            __RNvXNtCsdUSM20XaA0S_8indexmap3mapINtB2_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&v9,v18);
            if (0 <= v9) {
              v24 = 0;
              do {
                v15 = v23 + v24;
                if ((*(long *)(v15 + 0x10) != 4) || (**(int **)(v15 + 8) != 0x66657224)) {
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v23 + v24);
                  v21 = *(unsigned long *)(v15 + 0x18) ^ 0x8000000000000000;
                  if (0 <= (long)*(unsigned long *)(v15 + 0x18))
                    v21 = 5;
                  if (3 <= (long)v21) { // branch-flip
                    if (v21 != 3) { // branch-flip
                      if (v21 != 4) // branch-flip
                        __RNvXNtCsdUSM20XaA0S_8indexmap3mapINtB2_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&v12,v15 + 0x18);
                      else {
                        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(v11,v23 + v24 + 0x20);
                        v12 = (long *)0x8000000000000004;
                      }
                    }
                    else {
                      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v23 + v24 + 0x20);
                      v12 = (long *)0x8000000000000003;
                    }
                  }
                  else if (v21) { // branch-flip
                    if (v21 != 1) { // branch-flip
                      *(unsigned __int128 *)v11[0] = *(char (*)[16])(v23 + v24 + 0x20);
                      v12 = (long *)0x8000000000000002;
                    }
                    else {
                      v11[0][0] = *(char *)(v23 + v24 + 0x20);
                      v12 = (long *)0x8000000000000001;
                    }
                  }
                  else {
                    v12 = (long *)0x8000000000000000;
                  }
                  __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(v3,&v9,v10,&v12);
                  v13 = *(unsigned long *)&v3[8];
                  v38 = *(unsigned long *)v42;
                  v39 = *(unsigned long *)&v42[8];
                  v40 = v43;
                  v41 = v48;
                  if (*(unsigned long *)&v3[8] != -1)
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&v13);
                }
                v24 += 0x68;
              } while (v25 * 0x68 - v24);
            }
          }
          else {
            __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&v8,&v18[1]);
            v9 = -0x7ffffffffffffffc;
          }
        }
        else {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v8,&v18[1]);
          v9 = -0x7ffffffffffffffd;
        }
      }
      else if (v21) { // branch-flip
        if (v21 != 1) { // branch-flip
          v9 = -0x7ffffffffffffffe;
          v31 = v18[2];
          v30 = (undefined7)(v18[1] >> 8);
          v8 = (char)v18[1];
        }
        else {
          v8 = *(char *)&v18[1];
          v9 = -0x7fffffffffffffff;
        }
      }
      else {
        v9 = -0x8000000000000000;
      }
      v43 = v33;
      v44 = v34;
      v45 = v35;
      v46 = v36;
      v47 = v37;
      *(unsigned long *)&v42[8] = v32;
      *(unsigned long *)v42 = v31;
      v3[8] = v8;
      *(unsigned long *)v3 = v9;
      memcpy(&v3[9],&v30,7);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(a0);
      *(unsigned long *)a0[2] = v43;
      *(unsigned long *)&a0[2][8] = v44;
      *(unsigned long *)a0[3] = v45;
      *(unsigned long *)&a0[3][8] = v46;
      *(unsigned long *)a0[4] = v47;
      *a0 = *(unsigned __int128 *)v3;
      a0[1] = *(unsigned __int128 *)v42;
      v23 = a3[2];
      if (v23 == *a3)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(a3);
      v20 = (char (*)[16])(a3[1] + v23 * 0x18);
      *(unsigned long *)&v2[8] = (unsigned long)v27;
      *(unsigned long *)v2 = v7;
      *(unsigned long *)v20[1] = v28;
      *v20 = *(unsigned __int128 *)v2;
      a3[2] = v23 + 1;
      v23 = __RNvCsjRfj4QlNGuc_5tools21inline_refs_recursive(a0,a1,a2,a3);
      if (!a3[2])
        return v23;
      v24 = a3[2] + -1;
      a3[2] = v24;
      v18 = (unsigned long *)(a3[1] + v24 * 0x18);
      v21 = *v18;
      if (0xfffffffffffffffd < v21 - 1)
        return v23;
      v17 = (long *)v18[1];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v21,1); // return-dupe
      return v23;
    }
    *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    *(unsigned long *)v3 = (unsigned long)&v14;
    *(unsigned long *)&v42[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v42 = (unsigned long)&v7;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v12,0x1093a8a00,v3);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v3);
    v23 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECsjRfj4QlNGuc_5tools(&v12,v3);
    v21 = v7;
  }
  else {
label_103392314:
    *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    *(unsigned long *)v3 = (unsigned long)&v12;
    v23 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093ab5fb,v3);
  }
  if (!v21)
    return v23;
  v17 = v27;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v21,1);
  return v23;
}
