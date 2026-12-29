// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::native_os_string::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::SliceRead>>
// Address: 0x100ceca70; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvNtCslVgUnQAawMN_9delta_ipc16native_os_string11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtB13_4read9SliceReadEECs8hsSsqM5tuH_9delta_app(long *a0,void *a1)
{
  unsigned long v1; // x11 | x12
  unsigned long v2; // x11
  unsigned char v3; // w16
  char v4; // w12 | w13 | w8
  long v5; // stack - 0x38 | x8
  long v6; // x13 | x8
  unsigned long v7; // x10
  unsigned long v8; // x12
  unsigned __int128 v9; // x1:x0
  long v10; // stack - 0x30 | x0
  long v11; // stack - 0x28 | x9
  
  v2 = ((unsigned long *)a1)[4];
  if (((unsigned long *)a1)[5] < v2) {
    v6 = *(long *)((long)a1 + 0x18);
    v7 = ((unsigned long *)a1)[5] + 2;
    do {
      v3 = *(unsigned char *)(v6 + v7 + -2);
      if (0x21 <= v3 || !(1L << (v3 & 0x3fUL) & 0x100002600U)) {
        if (v3 == 0x6e) {
          v8 = v7 - 1;
          ((unsigned long *)a1)[5] = v8;
          v1 = v8;
          if (v8 <= v2)
            v1 = v2;
          if (v2 <= v8) { // branch-flip
label_100cecba8:
            v5 = 5;
          }
          else {
            v4 = *(char *)(v6 + v7 + -1);
            ((unsigned long *)a1)[5] = v7;
            if (v4 == 'u') {
              if (v7 == v1) goto label_100cecba8;
              v4 = *(char *)(v6 + v7);
              ((unsigned long *)a1)[5] = v7 + 1;
              if (v4 == 'l') {
                if (v7 + 1 == v1) goto label_100cecba8;
                v4 = *(char *)(v6 + v7 + 1);
                ((long *)a1)[5] = v7 + 2;
                if (v4 == 'l') {
                  *a0 = -1;
                  a0[1] = (long)a1 + 0x18;
                  a0[2] = (long)a1;
                  return;
                }
              }
            }
            v5 = 9;
          }
          v9 = __RNvXs5_NtCsiplOEWqr4uH_10serde_json4readNtB5_9SliceReadNtB5_4Read8position();
          v10 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&v5,SUB168(v9,0),SUB168(v9,8));
          goto label_100cecbcc;
        }
        break;
      }
      ((long *)a1)[5] = v7 - 1;
      v7 += 1;
    } while (v7 - v2 != 2);
  }
  __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read9SliceReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1l_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1l_11Deserialize11deserialize10VecVisitorhEECs8hsSsqM5tuH_9delta_app(&v5,a1);
  if (v5 != -1) {
    *a0 = v5;
    a0[1] = v10;
    a0[2] = v11;
    return;
  }
label_100cecbcc:
  *a0 = -2;
  a0[1] = v10;
  return;
}
