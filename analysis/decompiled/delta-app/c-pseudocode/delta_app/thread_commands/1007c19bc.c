// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_commands::participant_names
// Address: 0x1007c19bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app15thread_commands17participant_names(unsigned long a0,unsigned long a1)
{
  unsigned long v1; // stack - 0x80 | x11
  unsigned long v2; // stack - 0x60 | stack - 0x78 | stack - 0x80 | x10 | x11
  long v3; // stack - 0x38 | x9
  unsigned long v4; // stack - 0x78 | x10
  unsigned long v5; // stack - 0x38 | stack - 0x70 | stack - 0x80 | x11 | x8 | x9
  long v6; // stack - 0x30 | stack - 0x68 | x10 | x8
  unsigned long v7; // stack - 0x60 | stack - 0x80 | x11
  unsigned long v8; // stack - 0x58
  long v9; // stack - 0x38 | stack - 0x50 | x9
  unsigned long v10; // stack - 0x30 | stack - 0x48 | x10
  unsigned long v11; // stack - 0x28 | stack - 0x40 | x8
  unsigned long v12; // stack - 0x30 | x10
  unsigned long v13; // stack - 0x28 | stack - 0x40 | x8
  
  __RNvMs8_NtCsd3o7nXBhynO_6thread16request_messagesNtB7_6Thread29collect_messages_with_authors(&v2,a1,0,1,0x109534be0);
  v1 = v2;
  v6 = v4 + v5 * 0x70;
  v2 = v4;
  v5 = v1;
  __RINvXsd_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3setINtB6_8BTreeSetNtNtBc_6string6StringEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorB18_E9from_iterINtNtNtB1B_8adapters10filter_map9FilterMapINtNtNtBc_3vec9into_iter8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages7MessageENCNvNtCs8hsSsqM5tuH_9delta_app15thread_commands17participant_namess_0EEB4S_(&v3,&v2);
  if (!v3)
    v13 = 0;
  v2 = v3 != 0;
  v4 = 0;
  v5 = v3;
  v6 = v12;
  v8 = 0;
  v9 = v3;
  v10 = v12;
  v7 = v2;
  v11 = v13;
  __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecNtNtB8_6string6StringEINtB4_18SpecFromIterNestedB13_INtNtNtNtB8_11collections5btree3set8IntoIterB13_EE9from_iterCs8hsSsqM5tuH_9delta_app(a0,&v2);
  return;
}
