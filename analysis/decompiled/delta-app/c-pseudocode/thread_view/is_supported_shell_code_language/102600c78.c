// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::is_supported_shell_code_language
// Address: 0x102600c78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvCs8IpwkmZUuEM_11thread_view32is_supported_shell_code_language(void *a0,unsigned long a1)
{
  bool v1; // tmpzr | w21 | zr
  unsigned int *v2; // x0 | x20
  unsigned int v3; // w8
  unsigned long v4; // x8
  unsigned char *v5; // x8
  unsigned char *v6; // x8
  unsigned int v7; // w9
  long v8; // x9
  unsigned int *v9; // x10
  unsigned int *v10; // x10
  unsigned long *v11; // x10
  unsigned long *v12; // x10
  unsigned long v13; // d3 | x22
  unsigned char v14; // h3 | w10
  unsigned char v15; // s3
  unsigned char v16; // s3
  unsigned char v17; // d3
  unsigned char v18; // d3
  unsigned char v19; // d3
  unsigned char v20; // d3
  unsigned long v21; // d4 | x10 | x11 | x8
  
  if (0 <= (long)a1) goto label_102600ca0;
  v13 = 0;
  do {
    a0 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,a1);
label_102600ca0:
    if (!a1)
      return 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = 1;
    v2 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1);
  } while (!v2);
  memcpy(v2,a0,a1);
  if (8 <= a1) { // branch-flip
    if (0x40 <= a1) { // branch-flip
      v4 = a1 & 0x7fffffffffffffc0;
      v21 = a1 & 0x7fffffffffffffc0;
      v9 = &v2[8];
      do {
        *(unsigned char *)&v9[-8] = -((unsigned char)(*(unsigned char *)&v9[-8] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-8];
        ((unsigned char *)v9)[-0x1f] = -((unsigned char)(((unsigned char *)v9)[-0x1f] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x1f];
        ((unsigned char *)v9)[-0x1e] = -((unsigned char)(((unsigned char *)v9)[-0x1e] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x1e];
        ((unsigned char *)v9)[-0x1d] = -((unsigned char)(((unsigned char *)v9)[-0x1d] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x1d];
        *(unsigned char *)&v9[-7] = -((unsigned char)(*(unsigned char *)&v9[-7] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-7];
        ((unsigned char *)v9)[-0x1b] = -((unsigned char)(((unsigned char *)v9)[-0x1b] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x1b];
        ((unsigned char *)v9)[-0x1a] = -((unsigned char)(((unsigned char *)v9)[-0x1a] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x1a];
        ((unsigned char *)v9)[-0x19] = -((unsigned char)(((unsigned char *)v9)[-0x19] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x19];
        *(unsigned char *)&v9[-6] = -((unsigned char)(*(unsigned char *)&v9[-6] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-6];
        ((unsigned char *)v9)[-0x17] = -((unsigned char)(((unsigned char *)v9)[-0x17] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x17];
        ((unsigned char *)v9)[-0x16] = -((unsigned char)(((unsigned char *)v9)[-0x16] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x16];
        ((unsigned char *)v9)[-0x15] = -((unsigned char)(((unsigned char *)v9)[-0x15] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x15];
        *(unsigned char *)&v9[-5] = -((unsigned char)(*(unsigned char *)&v9[-5] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-5];
        ((unsigned char *)v9)[-0x13] = -((unsigned char)(((unsigned char *)v9)[-0x13] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x13];
        ((unsigned char *)v9)[-0x12] = -((unsigned char)(((unsigned char *)v9)[-0x12] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x12];
        ((unsigned char *)v9)[-0x11] = -((unsigned char)(((unsigned char *)v9)[-0x11] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0x11];
        *(unsigned char *)&v9[-4] = -((unsigned char)(*(unsigned char *)&v9[-4] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-4];
        ((unsigned char *)v9)[-0xf] = -((unsigned char)(((unsigned char *)v9)[-0xf] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0xf];
        ((unsigned char *)v9)[-0xe] = -((unsigned char)(((unsigned char *)v9)[-0xe] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0xe];
        ((unsigned char *)v9)[-0xd] = -((unsigned char)(((unsigned char *)v9)[-0xd] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0xd];
        *(unsigned char *)&v9[-3] = -((unsigned char)(*(unsigned char *)&v9[-3] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-3];
        ((unsigned char *)v9)[-0xb] = -((unsigned char)(((unsigned char *)v9)[-0xb] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-0xb];
        ((unsigned char *)v9)[-10] = -((unsigned char)(((unsigned char *)v9)[-10] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-10];
        ((unsigned char *)v9)[-9] = -((unsigned char)(((unsigned char *)v9)[-9] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-9];
        *(unsigned char *)&v9[-2] = -((unsigned char)(*(unsigned char *)&v9[-2] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-2];
        ((unsigned char *)v9)[-7] = -((unsigned char)(((unsigned char *)v9)[-7] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-7];
        ((unsigned char *)v9)[-6] = -((unsigned char)(((unsigned char *)v9)[-6] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-6];
        ((unsigned char *)v9)[-5] = -((unsigned char)(((unsigned char *)v9)[-5] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-5];
        *(unsigned char *)&v9[-1] = -((unsigned char)(*(unsigned char *)&v9[-1] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[-1];
        ((unsigned char *)v9)[-3] = -((unsigned char)(((unsigned char *)v9)[-3] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-3];
        ((unsigned char *)v9)[-2] = -((unsigned char)(((unsigned char *)v9)[-2] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-2];
        ((unsigned char *)v9)[-1] = -((unsigned char)(((unsigned char *)v9)[-1] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[-1];
        v10 = &v9[0x10];
        *(unsigned char *)v9 = -((unsigned char)(*(unsigned char *)v9 + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)v9;
        ((unsigned char *)v9)[1] = -((unsigned char)(((unsigned char *)v9)[1] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[1];
        ((unsigned char *)v9)[2] = -((unsigned char)(((unsigned char *)v9)[2] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[2];
        ((unsigned char *)v9)[3] = -((unsigned char)(((unsigned char *)v9)[3] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[3];
        *(unsigned char *)&v9[1] = -((unsigned char)(*(unsigned char *)&v9[1] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[1];
        ((unsigned char *)v9)[5] = -((unsigned char)(((unsigned char *)v9)[5] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[5];
        ((unsigned char *)v9)[6] = -((unsigned char)(((unsigned char *)v9)[6] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[6];
        ((unsigned char *)v9)[7] = -((unsigned char)(((unsigned char *)v9)[7] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[7];
        *(unsigned char *)&v9[2] = -((unsigned char)(*(unsigned char *)&v9[2] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[2];
        ((unsigned char *)v9)[9] = -((unsigned char)(((unsigned char *)v9)[9] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[9];
        ((unsigned char *)v9)[10] = -((unsigned char)(((unsigned char *)v9)[10] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[10];
        ((unsigned char *)v9)[0xb] = -((unsigned char)(((unsigned char *)v9)[0xb] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0xb];
        *(unsigned char *)&v9[3] = -((unsigned char)(*(unsigned char *)&v9[3] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[3];
        ((unsigned char *)v9)[0xd] = -((unsigned char)(((unsigned char *)v9)[0xd] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0xd];
        ((unsigned char *)v9)[0xe] = -((unsigned char)(((unsigned char *)v9)[0xe] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0xe];
        ((unsigned char *)v9)[0xf] = -((unsigned char)(((unsigned char *)v9)[0xf] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0xf];
        *(unsigned char *)&v9[4] = -((unsigned char)(*(unsigned char *)&v9[4] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[4];
        ((unsigned char *)v9)[0x11] = -((unsigned char)(((unsigned char *)v9)[0x11] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x11];
        ((unsigned char *)v9)[0x12] = -((unsigned char)(((unsigned char *)v9)[0x12] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x12];
        ((unsigned char *)v9)[0x13] = -((unsigned char)(((unsigned char *)v9)[0x13] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x13];
        *(unsigned char *)&v9[5] = -((unsigned char)(*(unsigned char *)&v9[5] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[5];
        ((unsigned char *)v9)[0x15] = -((unsigned char)(((unsigned char *)v9)[0x15] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x15];
        ((unsigned char *)v9)[0x16] = -((unsigned char)(((unsigned char *)v9)[0x16] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x16];
        ((unsigned char *)v9)[0x17] = -((unsigned char)(((unsigned char *)v9)[0x17] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x17];
        *(unsigned char *)&v9[6] = -((unsigned char)(*(unsigned char *)&v9[6] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[6];
        ((unsigned char *)v9)[0x19] = -((unsigned char)(((unsigned char *)v9)[0x19] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x19];
        ((unsigned char *)v9)[0x1a] = -((unsigned char)(((unsigned char *)v9)[0x1a] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x1a];
        ((unsigned char *)v9)[0x1b] = -((unsigned char)(((unsigned char *)v9)[0x1b] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x1b];
        *(unsigned char *)&v9[7] = -((unsigned char)(*(unsigned char *)&v9[7] + 0xbf) < 0x1a) & 0x20U | *(unsigned char *)&v9[7];
        ((unsigned char *)v9)[0x1d] = -((unsigned char)(((unsigned char *)v9)[0x1d] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x1d];
        ((unsigned char *)v9)[0x1e] = -((unsigned char)(((unsigned char *)v9)[0x1e] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x1e];
        ((unsigned char *)v9)[0x1f] = -((unsigned char)(((unsigned char *)v9)[0x1f] + 0xbf) < 0x1a) & 0x20U | ((unsigned char *)v9)[0x1f];
        v21 -= 0x40;
        v9 = v10;
      } while (v21);
      if (a1 != v4) {
        v21 = v4;
        if (!(a1 & 0x38)) goto label_102600dcc;
        goto label_102600d88;
      }
    }
    else {
      v21 = 0;
label_102600d88:
      v4 = a1 & 0x7ffffffffffffff8;
      v8 = v21 - v4;
      v11 = (unsigned long *)((long)v2 + v21);
      do {
        v13 = *v11;
        v14 = (unsigned long)v13 >> 8;
        v15 = (unsigned long)v13 >> 0x10;
        v16 = (unsigned long)v13 >> 0x18;
        v17 = (unsigned long)v13 >> 0x20;
        v18 = (unsigned long)v13 >> 0x28;
        v19 = (unsigned long)v13 >> 0x30;
        v20 = (unsigned long)v13 >> 0x38;
        v21 = CONCAT17(-((unsigned char)(v20 + 0xbf) < 0x1a),CONCAT16(-((unsigned char)(v19 + 0xbf) < 0x1a),CONCAT15(-((unsigned char)(v18 + 0xbf) < 0x1a),CONCAT14(-((unsigned char)(v17 + 0xbf) < 0x1a),CONCAT13(-((unsigned char)(v16 + 0xbf) < 0x1a),CONCAT12(-((unsigned char)(v15 + 0xbf) < 0x1a),CONCAT11(-((unsigned char)(v14 + 0xbf) < 0x1a),-((unsigned char)((unsigned char)v13 + 0xbf) < 0x1a)))))))) & 0x2020202020202020;
        v12 = &v11[1];
        *v11 = CONCAT17((unsigned char)(v21 >> 0x38) | v20,CONCAT16((unsigned char)(v21 >> 0x30) | v19,CONCAT15((unsigned char)(v21 >> 0x28) | v18,CONCAT14((unsigned char)(v21 >> 0x20) | v17,CONCAT13((unsigned char)(v21 >> 0x18) | v16,CONCAT12((unsigned char)(v21 >> 0x10) | v15,CONCAT11((unsigned char)(v21 >> 8) | v14,(unsigned char)v21 | (unsigned char)v13)))))));
        v8 += 8;
        v11 = v12;
      } while (v8);
      if (a1 != v4) goto label_102600dcc;
    }
  }
  else {
    v4 = 0;
label_102600dcc:
    v8 = a1 - v4;
    v5 = &((unsigned char *)v2)[v4];
    do {
      v14 = 0x20;
      if (0x1a <= (unsigned int)*v5 - 0x41)
        v14 = 0;
      v6 = &v5[1];
      *v5 = v14 | *v5;
      v8 -= 1;
      v5 = v6;
    } while (v8);
  }
  v1 = 0;
  if (4 <= (long)a1) { // branch-flip
    if (a1 != 4) {
      if (a1 != 5) { // branch-flip
        if (a1 == 0xb)
          v1 = *(long *)v2 == 0x7263736c6c656873 && *(long *)((long)v2 + 3) == 0x7470697263736c6c;
      }
      else {
        v1 = *v2 == 0x6c656873 && *(char *)&v2[1] == 'l';
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1,1); // return-dupe
      return v1;
    }
    v3 = *v2;
    v7 = 0x68736162;
  }
  else {
    if (a1 != 2) {
      if (a1 == 3) {
        if (*(unsigned short *)v2 != 0x737a || ((char *)v2)[2] != 'h') // branch-flip
          v1 = *(unsigned short *)v2 == 0x736b && ((char *)v2)[2] == 'h';
        else {
          v1 = 1;
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1,1);
      return v1;
    }
    v3 = *(unsigned short *)v2;
    v7 = 0x6873;
  }
  v1 = v3 == v7;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1,1);
  return v1;
}
