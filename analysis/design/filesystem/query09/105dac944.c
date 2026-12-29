// Generated c pseudocode; not original source.
// Address: 0x105dac944; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtCshRqPpPxSssl_21unicode_normalization9recompose14RecompositionsNtNtNtBU_3str4iter5CharsEECs3D23YHuNlAj_7deltadb(long *a0,char (*a1)[16])
{
  unsigned long v1; // x10
  unsigned long *v2; // x14
  unsigned int v3; // w10
  unsigned char v4; // tmp
  char v5 [16]; // q0 | stack - 0x88 | stack - 0xba | stack - 0xbc | stack - 0xc0 | w1 | w8 | w9 | x8
  char v6 [16]; // stack - 0x118 | x1:x0 | x8 | x9
  unsigned char *v7; // stack - 0xe8 | x11 | x8 | x9
  unsigned char v8; // w1 | w11 | w9
  unsigned long v9; // d0 | ram 0x107397510 | stack - 0x150
  unsigned long v10; // q0 | ram 0x107397518 | stack - 0x148
  long v11; // x13 | x8
  unsigned long v12; // d0 | stack - 0x10c | stack - 0x110 | w1 | w12 | w8 | w9
  unsigned long v13; // q0 | stack - 0x108 | x9
  char v14 [9]; // stack - 0x69
  char *v15; // stack - 0x90 | x8
  long v16; // d0 | stack - 0x138 | x8
  int v17; // stack - 0xa0 | w0 | w22
  unsigned long v18; // x0
  unsigned long v19; // d0 | q0 | stack - 0xd0 | stack - 0xf8 | x0 | x1 | x21 | x8
  unsigned int v20; // stack - 0x110 | stack - 0xc0 | w1 | w10 | w21 | w22 | w8 | w9
  unsigned long v21; // q0 | stack - 0xa0 | stack - 0xa8 | stack - 0xf8 | x0 | x1 | x10 | x20 | x22 | x8 | x9
  unsigned long v22; // x1
  unsigned int v23; // w8
  long v24; // stack - 0x120 | stack - 0x128 | x1 | x13 | x20 | x21 | x8
  char *v25; // d1 | stack - 0x80 | stack - 0x90 | stack - 0xb0 | x10 | x8 | x9
  unsigned long *v26; // x10
  unsigned long *v27; // d0 | stack - 0x100 | x0 | x10 | x12 | x13
  unsigned long *v28; // d0 | stack - 0x100 | x0 | x13
  long v29; // x13 | x8
  unsigned int v30; // stack - 0xa0 | w20 | w8
  unsigned long v31; // q1 | stack - 0xd8 | x0 | x2 | x20 | x22 | x8
  unsigned int *v32; // x0 | x20
  unsigned int *v33; // x20
  char v34 [16]; // q0 | ram 0x106fe71f0 | stack - 0x160 | x1:x0
  long v35; // q0 | stack - 0x130 | x8
  long v36; // stack - 0x128 | x20 | x8
  char v37 [16]; // d0 | q0 | ram 0x106fe71f0 | ram 0x107397510 | ram 0x107397518 | stack - 0x118 | stack - 0x120 | stack - 0x148 | stack - 0x150 | stack - 0x160 | x8 | x9
  unsigned long *v38; // d0 | stack - 0x100 | x0 | x10 | x12
  unsigned long v39; // q0 | stack - 0xf8 | x1 | x10 | x8 | x9
  unsigned long v40; // d1 | stack - 0xf0
  unsigned char *v41; // q1 | stack - 0xe8 | x11 | x8 | x9
  unsigned char *v42; // d1 | stack - 0xe0 | x9
  unsigned long v43; // q1 | stack - 0xd8 | x0 | x10
  unsigned long v44; // d0 | q0 | stack - 0xd0 | stack - 0xf8 | x1 | x11 | x8
  unsigned long v45; // q0 | stack - 0xc8
  char *v46; // d1 | stack - 0x80 | stack - 0xb0 | x10 | x8 | x9
  unsigned long v47; // q1 | stack - 0x78 | stack - 0xa8 | x10 | x22 | x8 | x9
  unsigned long v48; // stack - 0x9c | stack - 0xa0 | w22 | w8 | x8
  unsigned long v49; // stack - 0x88
  char *v50; // d1 | stack - 0x80
  unsigned long v51; // q1 | stack - 0x78
  
  v10 = dat_107397518;
  v9 = dat_107397510;
  v34 = dat_106fe71f0;
  v16 = 0;
  v35 = 1;
  *(unsigned __int128 *)v5 = a1[6];
  v46 = *(char **)a1[7];
  v47 = *(unsigned long *)&a1[7][8];
  v48 = *(unsigned long *)a1[8];
  v38 = *(unsigned long **)a1[2];
  v39 = *(unsigned long *)&a1[2][8];
  v40 = *(unsigned long *)a1[3];
  v41 = *(unsigned char **)&a1[3][8];
  v42 = *(unsigned char **)a1[4];
  v43 = *(unsigned long *)&a1[4][8];
  v44 = *(unsigned long *)a1[5];
  v45 = *(unsigned long *)&a1[5][8];
  *(unsigned __int128 *)v37 = *a1;
  v12 = *(unsigned long *)a1[1];
  v13 = *(unsigned long *)&a1[1][8];
  v36 = 0;
  while( true ) {
    v24 = *(unsigned long *)v37;
    do {
      while (v24) {
        v20 = *(unsigned int *)v5;
        if (v24 != 1) {
          if (*(unsigned int *)v5 & 1) { // branch-flip
            if (v47 <= (unsigned long)*(unsigned long *)&v37[8]) {
              v47 = 0;
label_105dad018:
              v17 = v48;
              v21 = v48 & 0xffffffff;
              v48 = CONCAT44(((unsigned int *)&v48)[1],0xffffffff);
              if (v17 == -1) {
label_105dad15c:
                if (((int)v12) && (v13)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v13 << 3,4);
                  v20 = *(unsigned int *)v5;
                }
                if ((v20) && (*(unsigned long *)&v5[8]))
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,*(unsigned long *)&v5[8] << 2,4);
                *a0 = v16;
                a0[1] = v35;
                a0[2] = v36;
                return;
              }
              goto label_105dad02c;
            }
            v25 = v46;
          }
          else {
            v21 = (unsigned short)*(unsigned short *)&v5[4];
            if (5 <= (unsigned short)*(unsigned short *)&v5[4]) goto label_105dad134;
            v25 = &v5[8];
            if (v21 <= (unsigned long)*(unsigned long *)&v37[8]) {
              if (*(unsigned short *)&v5[4])
                *(unsigned short *)&v5[4] = 0;
              goto label_105dad018;
            }
          }
          v20 = *(unsigned int *)&v25[*(unsigned long *)&v37[8] * 4];
          *(unsigned long *)v37 = 2;
label_105dad000:
          *(unsigned long *)&v37[8] += 1;
          v21 = v20;
          goto label_105dad02c;
        }
        if (*(unsigned int *)v5 & 1) { // branch-flip
          if ((unsigned long)*(unsigned long *)&v37[8] < v47) {
            v25 = v46;
label_105dacff4:
            v20 = *(unsigned int *)&v25[*(unsigned long *)&v37[8] * 4];
            *(unsigned long *)v37 = 1;
            goto label_105dad000;
          }
          v47 = 0;
        }
        else {
          v21 = (unsigned short)*(unsigned short *)&v5[4];
          if (5 <= (unsigned short)*(unsigned short *)&v5[4]) {
label_105dad134:
            __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v21,4,0x10993bd98);
            v21 = v22;
label_105dad148:
            __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v21,4,0x10993be98);
            v20 = v23;
            goto label_105dad15c;
          }
          if ((unsigned long)*(unsigned long *)&v37[8] < v21) {
            v25 = &v5[8];
            goto label_105dacff4;
          }
          if (*(unsigned short *)&v5[4])
            *(unsigned short *)&v5[4] = 0;
        }
        *(unsigned long *)&v6[8] = 0;
        *(unsigned long *)v6 = *(unsigned long *)&v37[8];
        *(unsigned __int128 *)v37 = *(unsigned __int128 *)v6 << 0x40;
        v24 = 0;
      }
label_105daca80:
      if (v44) {
        v19 = v44;
        v20 = v12;
label_105dacb0c:
        v21 = v39;
        v27 = v38;
        if (!(v20 & 1)) {
          v21 = (unsigned long)((unsigned short *)&v12)[2];
          if (5 <= v21) goto label_105dad134;
          v27 = &v13;
        }
        v31 = v43;
        if (v21 <= v43)
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v31,v21,s_10993bd80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        v30 = *(unsigned int *)((long)v27 + v43 * 8 + 4);
        v31 = v30;
        if (v43 + 1 != v19) { // branch-flip
          v43 += 1;
          v19 = __RNvNtCshRqPpPxSssl_21unicode_normalization7lookups25canonical_combining_class(v31);
        }
        else {
          if (v20) { // branch-flip
            v19 = v39 - v19;
            if (v19) goto label_105daccbc;
label_105dacba4:
            if (!(v20 & 1)) goto label_105dacd38;
label_105dacba8:
            if (v19 <= v39)
              v39 = v19;
          }
          else {
            v19 = ((unsigned short *)&v12)[2] - v19;
            if (!v19) goto label_105dacba4;
label_105daccbc:
            v18 = 0;
            do {
              v1 = v18 + v44;
              if (!(v12 & 1)) {
                v21 = (unsigned long)((unsigned short *)&v12)[2];
                if (5 <= v21) goto label_105dad134;
                v27 = &v13;
                if (v1 < v21) goto label_105dacd00;
label_105dad1d0:
                v34 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v18 + v44,v21,s_10993bcc0);
                v21 = SUB168(v34,8);
                v18 = SUB168(v34,0);
                v34 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v18,v21,s_10993bcd8); // return-dupe
                v21 = SUB168(v34,8);
                v31 = SUB168(v34,0);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v31,v21,s_10993bd80);
              }
              v21 = v39;
              if (v39 <= v1) goto label_105dad1d0;
              v27 = v38;
label_105dacd00:
              if (v21 <= v18) {
                v34 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v18,v21,s_10993bcd8);
                v21 = SUB168(v34,8);
                v31 = SUB168(v34,0);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v31,v21,s_10993bd80);
              }
              v21 = v18 + 1;
              v3 = ((unsigned int *)&v27[v1])[1];
              *(char *)&v27[v18] = *(char *)&v27[v1];
              ((unsigned int *)&v27[v18])[1] = v3;
              v18 = v21;
            } while (v19 != v21);
            if (v12 & 1) goto label_105dacba8;
label_105dacd38:
            if (v19 < ((unsigned short *)&v12)[2])
              v12._0_6_ = CONCAT24((short)v19,(unsigned int)v12);
          }
          v43 = 0;
          v44 = 0;
          v19 = __RNvNtCshRqPpPxSssl_21unicode_normalization7lookups25canonical_combining_class(v31);
        }
        if ((unsigned int)v48 != 0xffffffff) {
          v21 = (unsigned long)(unsigned int)v48;
          if (v48 & 0x100000000) { // branch-flip
            ((unsigned char *)&v48)[5] = (unsigned char)(v48 >> 0x28);
            v20 = (unsigned int)((unsigned char *)&v48)[5];
            if (((unsigned int)v19 & 0xff) <= v20) { // branch-flip
              if (!(v19 & 0xff)) {
                v48._5_3_ = (undefined3)(v48 >> 0x28);
                v48._0_5_ = (undefined5)v30;
                memcpy(&v37,&v34,0x10);
                goto label_105dad02c;
              }
            }
            else {
              v17 = __RNvNtCshRqPpPxSssl_21unicode_normalization9normalize7compose(v21,v31);
              if (v17 != -1) {
                v48 = CONCAT44(((unsigned int *)&v48)[1],v17);
                goto label_105daca80;
              }
            }
          }
          else {
            v17 = __RNvNtCshRqPpPxSssl_21unicode_normalization9normalize7compose(v21,v31);
            if (v17 != -1) {
              v48 = CONCAT44(((unsigned int *)&v48)[1],v17);
              goto label_105daca80;
            }
            if (!(v19 & 0xff)) {
              v48 = CONCAT44(((unsigned int *)&v48)[1],v30);
              goto label_105dad02c;
            }
          }
          v21 = v47;
          if (*(unsigned int *)v5 != 1) { // branch-flip
            if (4 <= (unsigned short)*(unsigned short *)&v5[4]) { // branch-flip
              __RINvNvMs5_NtCs3grtPqIjrqa_7tinyvec7tinyvecINtB8_7TinyVecpE4push22drain_to_heap_and_pushAcj4_ECs3D23YHuNlAj_7deltadb(&v15,&v5[4],v31);
              if ((*(unsigned int *)v5) && (*(unsigned long *)&v5[8]))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,*(unsigned long *)&v5[8] << 2,4);
              *(unsigned long *)&v5[8] = v49;
              *(unsigned long *)v5 = (unsigned long)v15;
              v46 = v50;
              v47 = v51;
            }
            else {
              *(unsigned int *)&v5[(unsigned short)*(unsigned short *)&v5[4] * 4UL + 8] = v30;
              *(unsigned short *)&v5[4] += 1;
            }
          }
          else {
            if (v47 == *(unsigned long *)&v5[8])
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVeccE8grow_oneCs3Y9O23Z6fDg_9gix_utils(&v5[8]);
            *(unsigned int *)&v46[v21 * 4] = v30;
            v47 = v21 + 1;
          }
          v21 = v48;
          v48._0_5_ = CONCAT14(1,(unsigned int)v48);
          ((unsigned short *)&v48)[3] = SUB82(v21,6);
          v48._0_6_ = CONCAT15((char)v19,(undefined5)v48);
          goto label_105daca80;
        }
        if (v19 & 0xff) {
          v21 = v31;
          goto label_105dad02c;
        }
        ((unsigned int *)&v48)[1] = (unsigned int)(v48 >> 0x20);
        v48 = CONCAT44(((unsigned int *)&v48)[1],v30);
        goto label_105daca80;
      }
      if ((v41) && (v41 != v42)) {
        v8 = *v41;
        v20 = v8;
        v7 = &v41[1];
        if ((char)v8 <= '\xff') {
          if (v8 <= 0xdf) {
            v20 = v41[1] & 0x3f | (v8 & 0x1f) << 6;
            v7 = &v41[2];
            goto label_105dacc10;
          }
          v20 = v41[2] & 0x3f | (v41[1] & 0x3f) << 6;
          if (v8 <= 0xef) {
            v20 |= (v8 & 0x1f) << 0xc;
            v7 = &v41[3];
            goto label_105dacc10;
          }
          v7 = &v41[4];
          v20 = v41[3] & 0x3f | v20 << 6 | (v8 & 7) << 0x12;
          v41 = v7;
          if (v45 & 1) goto label_105dacb34;
label_105dacc14:
          if (0x80 <= v20) {
            v30 = v20 - 0xac00;
            if (0xae9 <= v30 >> 2) { // branch-flip
              *(unsigned __int128 *)v6 = __RNvNtCshRqPpPxSssl_21unicode_normalization7lookups26canonical_fully_decomposed(v20);
              if (SUB168(*(unsigned __int128 *)v6,0)) {
                if (SUB168(*(unsigned __int128 *)v6,8)) {
                  v24 = SUB168(*(unsigned __int128 *)v6,8) << 2;
                  v32 = SUB168(*(unsigned __int128 *)v6,0);
                  do {
                    v33 = &v32[1];
                    __RNvMs_NtCshRqPpPxSssl_21unicode_normalization9decomposeINtB4_14DecompositionsNtNtNtCs8Mbv00yxnRz_4core3str4iter5CharsE9push_backCs3D23YHuNlAj_7deltadb(&v12,*v32);
                    v24 -= 4;
                    v32 = v33;
                  } while (v24);
                }
                goto label_105daca80;
              }
            }
            else {
label_105daca20:
              __RNvMs_NtCshRqPpPxSssl_21unicode_normalization9decomposeINtB4_14DecompositionsNtNtNtCs8Mbv00yxnRz_4core3str4iter5CharsE9push_backCs3D23YHuNlAj_7deltadb(&v12,(v30 & 0xffff) / 0x24c | 0x1100);
              __RNvMs_NtCshRqPpPxSssl_21unicode_normalization9decomposeINtB4_14DecompositionsNtNtNtCs8Mbv00yxnRz_4core3str4iter5CharsE9push_backCs3D23YHuNlAj_7deltadb(&v12,(v30 + ((v30 & 0xffff) / 0x24c) * -0x24c >> 2 & 0x3fff) / 7 + 0x1161);
              v30 += ((v30 >> 2 & 0x3fff) / 7) * -0x1c;
              if (!(v30 & 0xffff)) goto label_105daca80;
              v20 = v30 + 0x11a7 & 0xffff;
            }
          }
label_105daca78:
          __RNvMs_NtCshRqPpPxSssl_21unicode_normalization9decomposeINtB4_14DecompositionsNtNtNtCs8Mbv00yxnRz_4core3str4iter5CharsE9push_backCs3D23YHuNlAj_7deltadb(&v12,v20);
          goto label_105daca80;
        }
label_105dacc10:
        v41 = v7;
        if (!(v45 & 1)) goto label_105dacc14;
label_105dacb34:
        if (v20 <= 0x7f) goto label_105daca78;
        v30 = v20 - 0xac00;
        if (v30 >> 2 <= 0xae8) goto label_105daca20;
        *(unsigned __int128 *)v6 = __RNvNtCshRqPpPxSssl_21unicode_normalization7lookups30compatibility_fully_decomposed(v20);
        v24 = SUB168(*(unsigned __int128 *)v6,8);
        v32 = SUB168(*(unsigned __int128 *)v6,0);
        if (!v32) {
          *(unsigned __int128 *)v6 = __RNvNtCshRqPpPxSssl_21unicode_normalization7lookups26canonical_fully_decomposed(v20);
          v24 = SUB168(*(unsigned __int128 *)v6,8);
          v32 = SUB168(*(unsigned __int128 *)v6,0);
          if (!v32) goto label_105daca78;
        }
        if (v24) {
          v24 <<= 2;
          do {
            v33 = &v32[1];
            __RNvMs_NtCshRqPpPxSssl_21unicode_normalization9decomposeINtB4_14DecompositionsNtNtNtCs8Mbv00yxnRz_4core3str4iter5CharsE9push_backCs3D23YHuNlAj_7deltadb(&v12,*v32);
            v24 -= 4;
            v32 = v33;
          } while (v24);
        }
        goto label_105daca80;
      }
      if ((unsigned int)v12 == 1) {
        if (!v39) goto label_105dacf58;
        v15 = v14;
        v21 = v39;
        v27 = v38;
        v25 = v15;
label_105dacddc:
        v15 = v25;
        if (2 <= v21) {
          if (0x15 <= v21) // branch-flip
            __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainThcENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyhNCNvMs_NtCshRqPpPxSssl_21unicode_normalization9decomposeINtB20_14DecompositionsNtNtNtB8_3str4iter5CharsE12sort_pending0E0INtNtB1b_3vec3VecBZ_EECs3Y9O23Z6fDg_9gix_utils(v27,v21,&v15);
          else {
            v24 = 0;
            v26 = &v27[1];
            do {
              v8 = *(unsigned char *)v26;
              if (v8 < *(unsigned char *)&v26[-1]) {
                v20 = ((unsigned int *)v26)[1];
                v11 = v24;
                do {
                  v29 = v11;
                  v2 = (unsigned long *)((long)v27 + v29);
                  v2[1] = *v2;
                  if (!v29) {
                    v28 = v27;
                    goto label_105dacec8;
                  }
                  v11 = v29 + -8;
                } while (v8 < *(unsigned char *)&v2[-1]);
                v28 = (unsigned long *)((long)v27 + v29);
label_105dacec8:
                *v28 = (unsigned long)v8 | (unsigned long)v20 << 0x20;
              }
              v26 = &v26[1];
              v24 += 8;
            } while (v26 != &v27[v21]);
          }
        }
        v20 = (unsigned int)v12;
        if ((unsigned int)v12 != 1) { // branch-flip
          v19 = v12 >> 0x20 & 0xffff;
          v44 = v19;
        }
        else {
          v44 = v39;
          v19 = v39;
        }
        goto label_105dacb0c;
      }
      v21 = (unsigned long)((unsigned short *)&v12)[2];
      if (((unsigned short *)&v12)[2]) {
        if (5 <= ((unsigned short *)&v12)[2]) goto label_105dad148;
        v15 = v14;
        v27 = &v13;
        v25 = v15;
        goto label_105dacddc;
      }
label_105dacf58:
      *(unsigned long *)&v37[8] = v10;
      *(unsigned long *)v37 = v9;
      v21 = v48 & 0xffffffff;
      v24 = 2;
    } while ((int)v48 == -1);
    v48 = CONCAT44(((unsigned int *)&v48)[1],0xffffffff);
label_105dad02c:
    v24 = v36;
    v20 = v21;
    if (0x80 <= v20) { // branch-flip
      v19 = 3;
      if (0x10000 <= v20)
        v19 = 4;
      v31 = 2;
      if (0x800 <= v20)
        v31 = v19;
      if ((unsigned long)(v16 - v36) < v31)
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v16,v36,v31,1,1);
      v8 = (unsigned char)v21 & 0x3f | 0x80;
      v7 = (unsigned char *)(v35 + v24);
      if (0x800 <= v20) { // branch-flip
        v4 = (unsigned char)(v20 >> 6) & 0x3f | 0x80;
        if (v20 >> 0x10) { // branch-flip
          *v7 = (unsigned char)(v20 >> 0x12) | 0xf0;
          v7[1] = (unsigned char)(v20 >> 0xc) & 0x3f | 0x80;
          v7[2] = v4;
          v7[3] = v8;
          v36 = 4;
        }
        else {
          *v7 = (unsigned char)(v20 >> 0xc) | 0xe0;
          v7[1] = v4;
          v7[2] = v8;
          v36 = 3;
        }
      }
      else {
        *v7 = (unsigned char)(v21 >> 6) | 0xc0;
        v7[1] = v8;
        v36 = 2;
      }
    }
    else {
      if (v16 == v36)
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v16,v36,1,1,1);
      *(unsigned char *)(v35 + v24) = v21;
      v36 = 1;
    }
    v36 += v24;
  }
}
