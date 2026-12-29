// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_load_progress_diagnostic_metadata
// Address: 0x100c64408; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app41history_load_progress_diagnostic_metadata(unsigned long *a0,unsigned long *a1)
{
  char v1 [8]; // stack - 0x90
  unsigned long v2; // d1 | stack - 0x188
  unsigned long v3; // stack - 0xf8
  char v4 [16]; // q0 | ram 0x10774e700 | ram 0x10774e710 | ram 0x107805e40 | ram 0x107805e50 | ram 0x107805e60 | ram 0x107805e70 | ram 0x107805e80 | ram 0x107805e90 | stack - 0x1a0 | stack - 0xe0 | x10 | x9
  long v5; // d0 | stack - 0x140 | stack - 0x88 | x8
  struct_12 *v6; // stack - 0x1a0 | x0 | x20 | x22 | x8
  char *v7; // stack - 0xd0 | x0
  long v8; // x8
  unsigned long v9; // x22
  char v10 [16]; // q0 | ram 0x10774e700 | stack - 0x1a0 | x1:x0
  unsigned long v11; // q1 | stack - 0x180
  unsigned long v12; // d0 | stack - 0x178
  char v13 [16]; // d0 | q0 | ram 0x109547ce0 | stack - 0x170
  char v14 [16]; // d1 | q0 | q1 | ram 0x109547cf0 | stack - 0x160
  long v15; // q1 | stack - 0x150 | x0
  long v16; // stack - 0x148 | x1 | x8
  unsigned long v17; // q0 | stack - 0x138 | stack - 0x80
  unsigned long v18; // d1 | stack - 0x130 | stack - 0x78
  unsigned long v19; // q1 | stack - 0x128 | stack - 0x70
  char v20 [16]; // q0 | stack - 0x120 | stack - 0x68
  char v21 [16]; // q1 | stack - 0x110 | stack - 0x58
  unsigned long v22; // stack - 0x100 | stack - 0x48 | x8
  char *v23; // stack - 0xf0 | x0
  unsigned long v24; // stack - 0xe8
  char *v25; // stack - 0xd0 | x0 | x8
  unsigned long v26; // stack - 0xc8 | x8
  long v27; // d0 | stack - 0x140 | stack - 0x88 | x8
  unsigned long v28; // q0 | stack - 0x80
  unsigned long v29; // d1 | stack - 0x78
  unsigned long v30; // q1 | stack - 0x70
  char v31 [16]; // q0 | stack - 0x68
  char v32 [16]; // q1 | stack - 0x58
  unsigned long v33; // stack - 0x48 | x8
  
  v9 = *a1;
  v8 = v9 - 2;
  if (v9 <= 1)
    v8 = 3;
  if (3 <= v8) { // branch-flip
    if (4 < v8) {
      if (v8 == 5) {
        v6 = (struct_12 *)(*dat_1099fcff8)();
        if (v6->field_0x10 != '\x01') { // branch-flip
          v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v16 = SUB168(v10,8);
          v15 = SUB168(v10,0);
          v6->field_0x8 = v16;
          v6->field_0x10 = 1;
        }
        else {
          v15 = v6->field_0x0;
          v16 = v6->field_0x8;
        }
        v6->field_0x0 = v15 + 1;
        v2 = 0;
        v11 = 8;
        v12 = 0;
        memcpy(&v13,&dat_109547ce0,0x10);
        memcpy(&v14,&dat_109547cf0,0x10);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
        if (!v7) goto label_100c64d98;
        builtin_strncpy(v7,"stage",5);
        v3 = 5;
        v23 = v7;
        v24 = 5;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1);
        if (v7) {
          *(unsigned long *)v7 = dat_107809bfe;
          *(unsigned long *)&v7[8] = CONCAT35(dat_107809c0b,dat_107809c06);
          *(unsigned long *)&v7[0xd] = CONCAT53(dat_107809c0e,dat_107809c0b);
          memcpy(&v4,&dat_107805e50,0x10);
          v26 = 0x15;
label_100c64c68:
          v25 = v7;
label_100c64c6c:
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&v2,&v3,v4);
          v5 = v27;
          v17 = v28;
          v18 = v29;
          v19 = v30;
          memcpy(&v20,&v31,0x10);
          memcpy(&v21,&v32,0x10);
          v22 = v33;
          if (v27 != -1)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v5);
          a0[4] = *(unsigned long *)&v13[8];
          a0[5] = *(unsigned long *)v14;
          a0[6] = *(unsigned long *)&v14[8];
          a0[7] = v15;
          a0[8] = v16;
          *a0 = v2;
          a0[1] = v11;
          a0[2] = v12;
          a0[3] = *(unsigned long *)v13;
          return;
        }
        goto label_100c64dd4;
      }
      v6 = (struct_12 *)(*dat_1099fcff8)();
      if (v6->field_0x10 != '\x01') { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        v6->field_0x8 = v16;
        v6->field_0x10 = 1;
      }
      else {
        v15 = v6->field_0x0;
        v16 = v6->field_0x8;
      }
      v6->field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      memcpy(&v13,&dat_109547ce0,0x10);
      memcpy(&v14,&dat_109547cf0,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
      if (!v7) goto label_100c64d98;
      builtin_strncpy(v7,"stage",5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1);
      if (v7) {
        v7[0x10] = 'o';
        v7[0x11] = 'u';
        v7[0x12] = 'n';
        v7[0x13] = 'd';
        *(unsigned long *)v7 = dat_107809c13;
        *(unsigned long *)&v7[8] = dat_107809c1b;
        memcpy(&v4,&dat_107805e40,0x10);
        v26 = 0x14;
        goto label_100c64c68;
      }
      goto label_100c64df8;
    }
    if (v8 != 3) {
      v6 = (struct_12 *)(*dat_1099fcff8)();
      if (v6->field_0x10 != '\x01') { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        v6->field_0x8 = v16;
        v6->field_0x10 = 1;
      }
      else {
        v15 = v6->field_0x0;
        v16 = v6->field_0x8;
      }
      v6->field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      memcpy(&v13,&dat_109547ce0,0x10);
      memcpy(&v14,&dat_109547cf0,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
      if (!v7) {
label_100c64d98:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
label_100c64da4:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
        goto label_100c64db0;
      }
      builtin_strncpy(v7,"stage",5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e,1);
      if (v7) {
        *(unsigned long *)v7 = dat_107809be0;
        *(unsigned long *)&v7[8] = CONCAT26(dat_107809bee,dat_107809be8);
        *(unsigned long *)&v7[0xe] = CONCAT62(dat_107809bf0,dat_107809bee);
        *(unsigned long *)&v7[0x16] = dat_107809bf6;
        memcpy(&v4,&dat_107805e60,0x10);
        v26 = 0x1e;
label_100c64a84:
        v25 = v7;
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&v2,&v3,v4);
        v5 = v27;
        v17 = v28;
        v18 = v29;
        v19 = v30;
        memcpy(&v20,&v31,0x10);
        memcpy(&v21,&v32,0x10);
        v22 = v33;
        if (v27 != -1)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
        v10 = dat_10774e700;
        if (!v7) goto label_100c64da4;
        v7[8] = 'd';
        *(unsigned long *)v7 = *(unsigned long *)&s_107809b70[0x32];
        v3 = 9;
        v23 = v7;
        v24 = 9;
        v25 = (char *)a1[1];
        memcpy(&v4,&dat_10774e700,0x10);
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&v2,&v3,v4);
        v5 = v27;
        v17 = v28;
        v18 = v29;
        v19 = v30;
        memcpy(&v20,&v31,0x10);
        memcpy(&v21,&v32,0x10);
        v22 = v33;
        if (v27 != -1)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v5);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
        if (v7) {
          builtin_strncpy(v7,"total",5);
          v3 = 5;
          v23 = v7;
          v24 = 5;
          v25 = (char *)a1[2];
          memcpy(&v4,&v10,0x10);
          goto label_100c64ba4;
        }
        goto label_100c64d98;
      }
      goto label_100c64dec;
    }
    v6 = (struct_12 *)(*dat_1099fcff8)();
    if (v6->field_0x10 != '\x01') { // branch-flip
      v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v16 = SUB168(v10,8);
      v15 = SUB168(v10,0);
      v6->field_0x8 = v16;
      v6->field_0x10 = 1;
    }
    else {
      v15 = v6->field_0x0;
      v16 = v6->field_0x8;
    }
    v6->field_0x0 = v15 + 1;
    v2 = 0;
    v11 = 8;
    v12 = 0;
    memcpy(&v13,&dat_109547ce0,0x10);
    memcpy(&v14,&dat_109547cf0,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
    if (!v7) goto label_100c64d98;
    builtin_strncpy(v7,"stage",5);
    v3 = 5;
    v23 = v7;
    v24 = 5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1);
    if (!v7) goto label_100c64dbc;
    *(unsigned long *)v7 = dat_107809bb0;
    *(unsigned long *)&v7[8] = CONCAT26(dat_107809bbe,dat_107809bb8);
    *(unsigned long *)&v7[0xe] = CONCAT62(dat_107809bc0,dat_107809bbe);
    memcpy(&v4,&dat_107805e70,0x10);
    v25 = v7;
    v26 = 0x16;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&v2,&v3,v4);
    v5 = v27;
    v17 = v28;
    v18 = v29;
    v19 = v30;
    memcpy(&v20,&v31,0x10);
    memcpy(&v21,&v32,0x10);
    v22 = v33;
    if (v27 != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1);
    if (v7) {
      *(unsigned long *)v7 = CONCAT17(dat_107809bcd,dat_107809bc6);
      *(unsigned long *)&v7[7] = CONCAT71(dat_107809bce,dat_107809bcd);
      v3 = 0xf;
      v23 = v7;
      v24 = 0xf;
      v25 = (char *)a1[2];
      memcpy(&v4,&dat_10774e700,0x10);
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&v2,&v3,v4);
      v5 = v27;
      v17 = v28;
      v18 = v29;
      v19 = v30;
      memcpy(&v20,&v31,0x10);
      memcpy(&v21,&v32,0x10);
      v22 = v33;
      if (v27 != -1)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v5);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1);
      if (!v7) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v7[7] = 'y';
      v7[8] = 't';
      v7[9] = 'e';
      v7[10] = 's';
      *(unsigned long *)v7 = dat_107809bd5;
      v3 = 0xb;
      v23 = v7;
      v24 = 0xb;
      *(unsigned long *)v4 = 0x8000000000000002;
      if (!(v9 & 1))
        *(unsigned long *)v4 = 0x8000000000000000;
      *(unsigned long *)&v4[8] = 0;
      v25 = (char *)a1[1];
      goto label_100c64c6c;
    }
  }
  else {
    if (v8) { // branch-flip
      if (v8 == 1) {
        v6 = (struct_12 *)(*dat_1099fcff8)();
        if (v6->field_0x10 != '\x01') { // branch-flip
          v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v16 = SUB168(v10,8);
          v15 = SUB168(v10,0);
          v6->field_0x8 = v16;
          v6->field_0x10 = 1;
        }
        else {
          v15 = v6->field_0x0;
          v16 = v6->field_0x8;
        }
        v6->field_0x0 = v15 + 1;
        v2 = 0;
        v11 = 8;
        v12 = 0;
        memcpy(&v13,&dat_109547ce0,0x10);
        memcpy(&v14,&dat_109547cf0,0x10);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
        if (!v7) goto label_100c64d98;
        builtin_strncpy(v7,"stage",5);
        v3 = 5;
        v23 = v7;
        v24 = 5;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
        if (v7) {
          *(unsigned long *)v7 = dat_1078060c0;
          *(unsigned long *)&v7[8] = dat_1078060c8;
          memcpy(&v4,&dat_10774e710,0x10);
          v25 = v7;
          v26 = 0x10;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8hsSsqM5tuH_9delta_app(v1,&v2,&v3,v4);
          v5 = v27;
          v17 = v28;
          v18 = v29;
          v19 = v30;
          memcpy(&v20,&v31,0x10);
          memcpy(&v21,&v32,0x10);
          v22 = v33;
          if (v27 != -1)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8hsSsqM5tuH_9delta_app(&v5);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
          if (v7) {
            v7[8] = 'd';
            *(unsigned long *)v7 = *(unsigned long *)&s_107809b70[0x17];
            v3 = 9;
            v23 = v7;
            v24 = 9;
            v25 = (char *)a1[1];
            memcpy(&v4,&dat_10774e700,0x10);
label_100c64ba4:
            goto label_100c64c6c;
          }
          goto label_100c64da4;
        }
        goto label_100c64dc8;
      }
      v6 = (struct_12 *)(*dat_1099fcff8)();
      if (v6->field_0x10 != '\x01') { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        v6->field_0x8 = v16;
        v6->field_0x10 = 1;
      }
      else {
        v15 = v6->field_0x0;
        v16 = v6->field_0x8;
      }
      v6->field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      memcpy(&v13,&dat_109547ce0,0x10);
      memcpy(&v14,&dat_109547cf0,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
      if (!v7) goto label_100c64d98;
      builtin_strncpy(v7,"stage",5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1);
      if (v7) {
        v7[0x10] = 'a';
        v7[0x11] = 's';
        *(unsigned long *)v7 = *(unsigned long *)&s_107809b70[0x20];
        *(unsigned long *)&v7[8] = *(unsigned long *)&s_107809b70[0x28];
        memcpy(&v4,&dat_107805e80,0x10);
        v26 = 0x12;
        goto label_100c64a84;
      }
    }
    else {
      v6 = (struct_12 *)(*dat_1099fcff8)();
      if (v6->field_0x10 != '\x01') { // branch-flip
        v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v16 = SUB168(v10,8);
        v15 = SUB168(v10,0);
        v6->field_0x8 = v16;
        v6->field_0x10 = 1;
      }
      else {
        v15 = v6->field_0x0;
        v16 = v6->field_0x8;
      }
      v6->field_0x0 = v15 + 1;
      v2 = 0;
      v11 = 8;
      v12 = 0;
      memcpy(&v13,&dat_109547ce0,0x10);
      memcpy(&v14,&dat_109547cf0,0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
      if (!v7) goto label_100c64d98;
      builtin_strncpy(v7,"stage",5);
      v3 = 5;
      v23 = v7;
      v24 = 5;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1);
      if (v7) {
        *(unsigned long *)v7 = *(unsigned long *)s_107809b70;
        *(unsigned long *)&v7[8] = CONCAT17(s_107809b70[0xf],s_107809b70._8_7_);
        *(unsigned long *)&v7[0xf] = CONCAT71(s_107809b70._16_7_,s_107809b70[0xf]);
        memcpy(&v4,&dat_107805e90,0x10);
        v26 = 0x17;
        goto label_100c64c68;
      }
label_100c64db0:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
label_100c64dbc:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x16);
label_100c64dc8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
label_100c64dd4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
label_100c64dec:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1e);
label_100c64df8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
}
