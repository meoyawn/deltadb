// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105c40f88
// Symbol: __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE26ensure_effective_seal_runsB7_
// Demangled: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>>::ensure_effective_seal_runs

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE26ensure_effective_seal_runsB7_(mut a0: *mut ()) // return-dupe x3
{
  let mut v1: bool; // w8
  let mut v2: *mut u64; // x8
  let mut v3: u8; // stack - 0x2671 | stack - 0x2688 | stack - 0x268f | stack - 0x26d1 | stack - 0x26e8 | stack - 0x2748 | stack - 0x29b8 | stack - 0x29c8 | stack - 0x29cf | w19 | w20 | w21 | w25 | w28 | w8 | w9
  let mut v4: u8; // stack - 0x2679 | stack - 0x2690 | stack - 0x26d9 | stack - 0x2a08 | w23 | w8 | w9
  let mut v5: [u8; 16]; // q0 | stack - 0x29c7 | stack - 0x29c8 | stack - 0x29ce | stack - 0x29cf | stack - 0x29d0
  let mut v6: [u8; 16]; // q0 | stack - 0x29c7 | stack - 0x29c8 | stack - 0x29ce | stack - 0x29cf | stack - 0x29d0
  let mut v7: [u8; 16]; // q1 | stack - 0x29b7 | stack - 0x29b8 | stack - 0x29bf | stack - 0x29c0
  let mut v8: [u8; 16]; // q3 | stack - 0x2878 | stack - 0x2880 | stack - 0x2987
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x2788 | stack - 0x2790
  let mut v10: [u8; 16]; // d1 | q1 | stack - 0x2778 | stack - 0x2780
  let mut v11: [u8; 16]; // d2 | q0 | stack - 0x2761 | stack - 0x2768 | stack - 0x2770
  let mut v12: [u8; 16]; // q0 | stack - 0x2761 | stack - 0x2768 | stack - 0x2770
  let mut v13: [u8; 16]; // d1 | q1 | stack - 0x2718 | stack - 0x2720 | stack - 0x2778 | stack - 0x2780
  let mut v14: [u8; 16]; // d1 | q1 | stack - 0x2718 | stack - 0x2720 | stack - 0x2778 | stack - 0x2780
  let mut v15: [u8; 16]; // d0 | d2 | q0 | stack - 0x2701 | stack - 0x2708 | stack - 0x2710 | stack - 0x2761 | stack - 0x2768 | stack - 0x2770
  let mut v16: [u8; 7]; // stack - 0x2670 | stack - 0x2747 | stack - 0x2977 | stack - 0x29bf | stack - 0x29c7
  let mut v17: [u8; 16]; // q1 | q2 | stack - 0x2680 | stack - 0x26bf | stack - 0x26c0 | stack - 0x27e0
  let mut v18: [u8; 16]; // q0 | stack - 0x2670 | stack - 0x2690 | stack - 0x26af | stack - 0x26b0
  let mut v19: [u8; 16]; // q0 | stack - 0x2674 | stack - 0x2678 | stack - 0x267c | stack - 0x2680 | stack - 0x27f0
  let mut v20: [u8; 16]; // q0 | stack - 0x2638 | stack - 0x2687 | stack - 0x2690 | stack - 0x2750 | stack - 0x2800 | stack - 0x28b0 | stack - 0x298f | stack - 0x29d0 | x1:x0
  let mut v21: [u8; 16]; // q0 | q1 | q2 | q3 | stack - 0x2617 | stack - 0x2618 | stack - 0x27e0 | stack - 0x27f0 | stack - 0x2800 | stack - 0x2860
  let mut v22: u8; // stack - 0x2669 | stack - 0x2679 | stack - 0x26c0 | stack - 0x26c9 | stack - 0x2740 | stack - 0x29c0
  let mut v23: [u8; 6]; // stack - 0x2687 | stack - 0x26bf | stack - 0x26e7
  let mut v24: u8; // stack - 0x2651 | stack - 0x2659 | stack - 0x26b1 | stack - 0x26b9 | stack - 0x29a8
  let mut v25: [u8; 6]; // stack - 0x26b7 | stack - 0x26df
  let mut v26: [u8; 9]; // tmp
  let mut v27: [u8; 9]; // tmp
  let mut v28: [u8; 9]; // tmp
  let mut v29: u32; // stack - 0x2678 | stack - 0x2694
  let mut v30: u8; // stack - 0x2661 | stack - 0x2681 | stack - 0x268f | stack - 0x26c1 | stack - 0x26d8 | stack - 0x26e1 | stack - 0x26ef | stack - 0x2738 | stack - 0x29b8 | stack - 0x29c8 | w19 | w20 | w21 | w28
  let mut v31: [u8; 5]; // stack - 0x26ce
  let mut v32: [u8; 7]; // stack - 0x2668 | stack - 0x273f | stack - 0x29bf
  let mut v33: [u8; 7]; // stack - 0x2660 | stack - 0x29b7
  let mut v34: [u8; 7]; // stack - 0x2650 | stack - 0x29a7
  let mut v35: u8; // stack - 0x2649 | stack - 0x29a0
  let mut v36: [u8; 7]; // stack - 0x2648 | stack - 0x299f
  let mut v37: u8; // stack - 0x2641 | stack - 0x2998
  let mut v38: [u8; 7]; // stack - 0x2640 | stack - 0x2997
  let mut v39: u8; // stack - 0x2639 | stack - 0x2990
  let mut v40: [u8; 7]; // stack - 0x2638 | stack - 0x298f
  let mut v41: u8; // stack - 0x2988
  let mut v42: [u8; 7]; // stack - 0x2987
  let mut v43: u8; // stack - 0x2978
  let mut v44: [u8; 7]; // stack - 0x2977
  let mut v45: u8; // stack - 0x2968
  let mut v46: [u8; 7]; // stack - 0x2967
  let mut v47: u8; // stack - 0x2960
  let mut v48: [u8; 7]; // stack - 0x293f
  let mut v49: u8; // stack - 0x2938
  let mut v50: [u8; 7]; // stack - 0x2937
  let mut v51: u64; // stack - 0x2850 | stack - 0x2880
  let mut v52: u64; // stack - 0x2848 | stack - 0x2878
  let mut v53: u64; // stack - 0x2840 | stack - 0x2870
  let mut v54: [u8; 7]; // stack - 0x2868
  let mut v55: u8; // stack - 0x2861
  let mut v56: [u8; 7]; // stack - 0x2860
  let mut v57: u8; // stack - 0x2859
  let mut v58: u64; // stack - 0x2829 | stack - 0x2858
  let mut v59: u64; // stack - 0x27b0 | stack - 0x2850
  let mut v60: u64; // d0 | d2 | stack - 0x2790 | stack - 0x2848
  let mut v61: u64; // q0 | q2 | stack - 0x2788 | stack - 0x2840
  let mut v62: [u8; 7]; // stack - 0x2838
  let mut v63: u8; // stack - 0x2831
  let mut v64: [u8; 7]; // stack - 0x2830
  let mut v65: u64; // d1 | stack - 0x2780 | stack - 0x2829
  let mut v66: *mut u64; // stack - 0x27a8 | stack - 0x2810 | x21 | x8
  let mut v67: u64; // q1 | stack - 0x2778 | stack - 0x27b0
  let mut v68: *mut u64; // stack - 0x27a0 | stack - 0x27a8 | x20 | x21 | x8
  let mut v69: *mut u64; // stack - 0x2798 | stack - 0x27a0 | x19 | x20 | x8
  let mut v70: u64; // d2 | stack - 0x2770
  let mut v71: [u8; 7]; // stack - 0x2768
  let mut v72: u8; // stack - 0x2761
  let mut v73: [u8; 7]; // stack - 0x2760
  let mut v74: u8; // stack - 0x2681 | stack - 0x26e1 | stack - 0x2748 | stack - 0x29b8 | stack - 0x29c8 | w9
  let mut v75: [u8; 7]; // stack - 0x2747 | stack - 0x29c7
  let mut v76: u8; // stack - 0x2740 | stack - 0x29c0
  let mut v77: [u8; 7]; // stack - 0x273f | stack - 0x29bf
  let mut v78: u8; // stack - 0x2738 | stack - 0x2748 | stack - 0x27ff | stack - 0x29b8 | stack - 0x29c8 | w27 | w9
  let mut v79: [u8; 3]; // stack - 0x2733
  let mut v80: u64; // d0 | d2 | stack - 0x2730 | stack - 0x2790
  let mut v81: u64; // q0 | q2 | stack - 0x2728 | stack - 0x2788
  let mut v82: u64; // d1 | stack - 0x2720 | stack - 0x2780
  let mut v83: u64; // q1 | stack - 0x2718 | stack - 0x2778
  let mut v84: u64; // d0 | d2 | stack - 0x2710 | stack - 0x2770
  let mut v85: [u8; 7]; // stack - 0x2708 | stack - 0x2768
  let mut v86: u8; // stack - 0x2701 | stack - 0x2761
  let mut v87: [u8; 7]; // stack - 0x2700 | stack - 0x2760
  let mut v88: *mut u64; // d0 | stack - 0x2690 | stack - 0x26f0 | stack - 0x29c7
  let mut v89: u8; // stack - 0x2688 | stack - 0x26e8 | stack - 0x2738 | stack - 0x29b8
  let mut v90: u8; // stack - 0x2681 | stack - 0x2688 | stack - 0x26e1 | stack - 0x26e8
  let mut v91: u8; // stack - 0x26e0
  let mut v92: u8; // stack - 0x2681 | stack - 0x268f | stack - 0x26d8 | stack - 0x26e1 | w28
  let mut v93: i32; // stack - 0x26d7
  let mut v94: u16; // stack - 0x26d3
  let mut v95: u8; // stack - 0x2671 | stack - 0x2688 | stack - 0x268f | stack - 0x26d1 | stack - 0x26d8 | stack - 0x29c8 | w28
  let mut v96: u8; // stack - 0x26d0
  let mut v97: u8; // stack - 0x26cf
  let mut v98: u8; // stack - 0x2669 | stack - 0x26c9 | stack - 0x29c0
  let mut v99: u8; // stack - 0x26c8
  let mut v100: [u8; 6]; // stack - 0x2687 | stack - 0x26c7 | stack - 0x26e7
  let mut v101: u8; // stack - 0x2661 | stack - 0x2671 | stack - 0x2688 | stack - 0x26c1 | stack - 0x26d1 | stack - 0x29b8 | stack - 0x29c8
  let mut v102: u8; // stack - 0x26c0
  let mut v103: [u8; 6]; // stack - 0x26bf
  let mut v104: u8; // stack - 0x2659 | stack - 0x26b9
  let mut v105: u8; // stack - 0x26b8
  let mut v106: [u8; 6]; // stack - 0x26b7
  let mut v107: u8; // stack - 0x2651 | stack - 0x26b1 | stack - 0x29a8
  let mut v108: u8; // stack - 0x26b0
  let mut v109: [u8; 6]; // stack - 0x26af
  let mut v110: u16; // stack - 0x26a9
  let mut v111: i32; // stack - 0x26a7
  let mut v112: u16; // stack - 0x26a3
  let mut v113: u8; // stack - 0x26a1
  let mut v114: u8; // stack - 0x26a0
  let mut v115: [u8; 7]; // stack - 0x269f
  let mut v116: u8; // stack - 0x2690 | stack - 0x29d0 | stack - 0x2a08 | w23 | w8 | w9
  let mut v117: u8; // stack - 0x2661 | stack - 0x268f | stack - 0x26c1 | stack - 0x29b8 | w19 | w21
  let mut v118: [u8; 5]; // stack - 0x268e
  let mut v119: u8; // stack - 0x2689
  let mut v120: u8; // stack - 0x2671 | stack - 0x2688 | stack - 0x268f | stack - 0x26d1 | stack - 0x26e8 | stack - 0x29c8 | stack - 0x29cf | w19 | w21 | w8
  let mut v121: [u8; 6]; // stack - 0x2687 | stack - 0x26e7 | stack - 0x29ce
  let mut v122: u8; // stack - 0x2671 | stack - 0x2681 | stack - 0x2688 | stack - 0x26d1 | stack - 0x26e1 | stack - 0x26e8 | stack - 0x29c8 | stack - 0x29cf | w8
  let mut v123: u32; // stack - 0x2680
  let mut v124: u32; // stack - 0x267c
  let mut v125: u32; // stack - 0x2678
  let mut v126: u32; // stack - 0x2674
  let mut v127: [u8; 7]; // stack - 0x2670 | stack - 0x29b7 | stack - 0x29c7
  let mut v128: u8; // stack - 0x2669 | stack - 0x26c9 | stack - 0x29c0
  let mut v129: [u8; 7]; // stack - 0x2668 | stack - 0x29bf
  let mut v130: u8; // stack - 0x2661 | stack - 0x2681 | stack - 0x26c1 | stack - 0x26e1 | stack - 0x29b8 | stack - 0x29c8 | w8
  let mut v131: [u8; 7]; // stack - 0x2660 | stack - 0x29b7
  let mut v132: u8; // stack - 0x2659 | stack - 0x26b9
  let mut v133: [u8; 7]; // stack - 0x2658
  let mut v134: u8; // stack - 0x2651 | stack - 0x26b1 | stack - 0x29a8
  let mut v135: [u8; 7]; // stack - 0x2650 | stack - 0x29a7
  let mut v136: u8; // stack - 0x2649 | stack - 0x29a0
  let mut v137: [u8; 7]; // stack - 0x2648 | stack - 0x299f
  let mut v138: u8; // stack - 0x2641 | stack - 0x2998
  let mut v139: [u8; 7]; // stack - 0x2640 | stack - 0x2997
  let mut v140: u8; // stack - 0x2639 | stack - 0x2990
  let mut v141: [u8; 7]; // stack - 0x2638 | stack - 0x298f
  let mut v142: u64; // d0 | d1 | q1 | stack - 0x2631 | stack - 0x27f0 | stack - 0x2988
  let mut v143: u64; // d0 | q0 | stack - 0x2621 | stack - 0x2978
  let mut v144: u8; // stack - 0x2619
  let mut v145: u8; // stack - 0x2618
  let mut v146: [u8; 6]; // stack - 0x2617
  let mut v147: u8; // stack - 0x25b8
  let mut v148: u32; // stack - 0x2520
  let mut v149: u32; // stack - 0x1378
  let mut v150: i64; // stack - 0x27b8 | x20 | x8 | x9
  let mut v151: u8; // stack - 0x2661 | stack - 0x26c1 | stack - 0x29b8
  let mut v152: u64; // q1 | stack - 0x2611 | stack - 0x27d0 | stack - 0x2968 | x10 | x8
  let mut v153: u64; // stack - 0x2679 | stack - 0x2689 | stack - 0x268e | stack - 0x268f | stack - 0x2690 | stack - 0x26d8 | stack - 0x26d9 | stack - 0x29d0 | stack - 0x2a08 | w19 | w21 | w23 | w28 | w8 | w9
  let mut v154: u64; // stack - 0x2687 | stack - 0x2688 | stack - 0x2689 | stack - 0x2690 | stack - 0x29ce | stack - 0x29cf | stack - 0x29d0 | stack - 0x2a08 | w20 | w23 | w8 | w9
  let mut v155: i64; // stack - 0x29e8 | x19
  let mut v156: *mut u64; // d0 | stack - 0x2690 | stack - 0x26f0 | stack - 0x29c7 | w20 | w8 | x10
  let mut v157: *mut u64; // stack - 0x2818 | x8
  let mut v158: u8; // stack - 0x2671 | stack - 0x2688 | stack - 0x26d1 | stack - 0x26e8 | stack - 0x29c8 | stack - 0x29cf | w8
  let mut v159: [u8; 16]; // d0 | q0 | stack - 0x2800 | stack - 0x29d0 | w27 | w8 | x9
  let mut v160: u8; // stack - 0x2671 | stack - 0x2688 | stack - 0x26d1 | stack - 0x2748 | stack - 0x29c8 | w28 | w8 | w9
  let mut v161: u8; // stack - 0x2688 | stack - 0x26e8 | w10
  let mut v162: *mut u64; // stack - 0x27a8 | x21 | x8
  let mut v163: i64; // stack - 0x27c0 | x27 | x28 | x8
  let mut v164: [u8; 7]; // stack - 0x2670 | stack - 0x2747 | stack - 0x29c7
  let mut v165: [u64; 151]; // stack - 0x2518
  let mut v166: i32; // stack - 0x2737 | w0 | w13 | w8
  let mut v167: *mut u64; // d0 | stack - 0x2690 | stack - 0x26f0 | stack - 0x2798 | stack - 0x27a0 | stack - 0x2808 | stack - 0x29c0 | stack - 0x29c7 | stack - 0x2a00 | stack - 0x2a28 | x0 | x19 | x20 | x23 | x27 | x8
  let mut v168: u64; // d0 | d1 | q0 | stack - 0x2619 | stack - 0x2669 | stack - 0x26c7 | stack - 0x2890 | stack - 0x2947 | stack - 0x2970 | stack - 0x29c0 | x0
  let mut v169: *mut u32; // x0
  let mut v170: u64; // d0 | d2 | q0 | stack - 0x2640 | stack - 0x2659 | stack - 0x26c0 | stack - 0x26d0 | stack - 0x26e0 | stack - 0x26e8 | stack - 0x2980 | stack - 0x29b0 | x0 | x1 | x25 | x8 | x9
  let mut v171: *mut u64; // x1
  let mut v172: *mut u64; // stack - 0x27a0 | stack - 0x2808 | stack - 0x2a28 | stack - 0x2a38 | stack - 0x2a40 | x0 | x1 | x10 | x20 | x22 | x23 | x28 | x8 | x9
  let mut v173: u64; // x1
  let mut v174: *mut u64; // x1
  let mut v175: *mut u64; // stack - 0x2798 | stack - 0x2808 | stack - 0x2810 | x1 | x19 | x2 | x20 | x21 | x26 | x27 | x8
  let mut v176: u8; // stack - 0x2679 | stack - 0x2690 | stack - 0x26b8 | stack - 0x26d9 | stack - 0x29d0 | stack - 0x2a08 | w23 | w8 | w9
  let mut v177: i32; // stack - 0x2698 | w8
  let mut v178: *mut i64; // stack - 0x2688 | x0 | x10 | x19 | x8
  let mut v179: u64; // d0 | d1 | d2 | q0 | q1 | q2 | ram 0x106fe7050 | stack - 0x2619 | stack - 0x2649 | stack - 0x2660 | stack - 0x2690 | stack - 0x26a9 | stack - 0x2738 | stack - 0x2790 | stack - 0x2970 | stack - 0x29a0 | stack - 0x29d0 | stack - 0x2a20 | x0 | x8 | x9
  let mut v180: *mut u64; // stack - 0x29e0 | stack - 0x2a48 | x10 | x26 | x8
  let mut v181: *mut u64; // stack - 0x2a28 | x8 | x9
  let mut v182: u64; // d0 | q0 | q1 | q2 | stack - 0x2611 | stack - 0x2629 | stack - 0x27d0 | stack - 0x27e8 | stack - 0x2968 | stack - 0x2980 | stack - 0x2988 | x10 | x8 | x9
  let mut v183: *mut u8; // stack - 0x2688 | stack - 0x27e0 | x8
  let mut v184: u64; // d0 | d2 | q0 | q1 | stack - 0x2629 | stack - 0x2640 | stack - 0x2659 | stack - 0x2670 | stack - 0x26c8 | stack - 0x26d8 | stack - 0x27e8 | stack - 0x2980 | stack - 0x29b0 | x25 | x26 | x8 | x9
  let mut v185: u64; // x8
  let mut v186: u64; // d0 | q0 | q1 | q2 | ram 0x106fe7058 | stack - 0x2641 | stack - 0x2788 | stack - 0x295f | stack - 0x2998 | stack - 0x29d0 | stack - 0x2a18 | x9
  let mut v187: u64; // d0 | d1 | ram 0x106fe71f0 | stack - 0x2681 | stack - 0x2780 | stack - 0x2957 | stack - 0x2a00 | x10
  let mut v188: *mut u64; // stack - 0x2798 | stack - 0x2808 | stack - 0x2810 | stack - 0x2a38 | stack - 0x2a40 | x0 | x1 | x10 | x19 | x20 | x21 | x22 | x27 | x8 | x9
  let mut v189: *mut u64; // stack - 0x2690 | stack - 0x26f0 | stack - 0x2798 | stack - 0x27a0 | stack - 0x2818 | stack - 0x29c0 | stack - 0x2a00 | stack - 0x2a20 | stack - 0x2a28 | x0 | x19 | x20 | x23 | x8
  let mut v190: *mut u64; // stack - 0x27a8 | stack - 0x2810 | stack - 0x2a38 | x21 | x8 | x9
  let mut v191: *mut [u8; 16]; // x21
  let mut v192: u64; // d0 | d1 | q0 | q1 | q2 | stack - 0x2629 | stack - 0x2640 | stack - 0x2750 | stack - 0x27e8 | stack - 0x2980 | stack - 0x29a8 | stack - 0x29d0 | x22 | x26 | x8 | x9
  let mut v193: *mut (); // x23 | x24
  let mut v194: i64; // stack - 0x27c0 | x24 | x27 | x28 | x8
  let mut v195: u64; // d0 | d2 | q1 | stack - 0x2611 | stack - 0x2658 | stack - 0x2670 | stack - 0x27d0 | stack - 0x2968 | stack - 0x2990 | x10 | x22 | x26 | x8 | x9
  let mut v196: *mut u8; // stack - 0x2528 | x26
  let mut v197: *mut u64; // x27
  let mut v198: i64; // stack - 0x2668 | stack - 0x2680 | stack - 0x27b8 | stack - 0x27c0 | x20 | x27 | x28 | x8 | x9
  let mut v199: i64; // stack - 0x2678 | stack - 0x27b8 | stack - 0x27c0 | stack - 0x2a58 | x19 | x20 | x25 | x27 | x28 | x8 | x9
  let mut v200: u64; // d0 | d2 | q0 | q1 | ram 0x106fe71f8 | stack - 0x2679 | stack - 0x2778 | stack - 0x294f | stack - 0x29d0 | stack - 0x29f8
  let mut v201: *mut u64; // d0 | stack - 0x26f0 | stack - 0x2808 | stack - 0x2818 | x1 | x2 | x26 | x27 | x8
  let mut v202: u64; // d0 | q0 | q2 | stack - 0x2671 | stack - 0x2688 | stack - 0x2850 | stack - 0x2930 | stack - 0x295f | stack - 0x29c8
  let mut v203: u64; // q0 | stack - 0x2661 | stack - 0x26bf | stack - 0x2888 | stack - 0x28a0 | stack - 0x2957 | stack - 0x29b8
  let mut v204: u64; // d2 | q0 | stack - 0x2651 | stack - 0x26b1 | stack - 0x2848 | stack - 0x2898 | stack - 0x294f | stack - 0x29a8
  let mut v205: u64; // d1 | q0 | stack - 0x2619 | stack - 0x26b7 | stack - 0x2880 | stack - 0x2890 | stack - 0x2947 | stack - 0x2970
  let mut v206: u64; // d1 | q0 | stack - 0x2688 | stack - 0x26e8 | stack - 0x2840 | stack - 0x2888 | stack - 0x2930
  let mut v207: u64; // q1 | stack - 0x26af | stack - 0x2878 | stack - 0x2880 | stack - 0x28a0
  let mut v208: u64; // d0 | d2 | stack - 0x26a7 | stack - 0x2870 | stack - 0x2878 | stack - 0x2898
  let mut v209: u64; // d0 | d1 | d3 | q1 | stack - 0x2611 | stack - 0x2750 | stack - 0x27d0 | stack - 0x2968 | stack - 0x29a0 | stack - 0x29d0 | x10 | x8 | x9
  let mut v210: u64; // d3 | stack - 0x2870 | stack - 0x2890 | stack - 0x28a0
  let mut v211: u64; // d0 | q0 | q1 | q3 | stack - 0x2629 | stack - 0x27e8 | stack - 0x2980 | stack - 0x2998
  let mut v212: u64; // q3 | stack - 0x2858 | stack - 0x2888 | stack - 0x2898
  let mut v213: i64; // stack - 0x29d8 | stack - 0x2a60 | x8 | x9
  let mut v214: i64; // stack - 0x2a58 | x22 | x25
  let mut v215: *mut u64; // stack - 0x29e0 | stack - 0x2a50 | x26 | x8
  let mut v216: *mut u64; // stack - 0x27a8 | stack - 0x2a38 | stack - 0x2a40 | x0 | x1 | x10 | x21 | x22 | x8 | x9
  let mut v217: i64; // stack - 0x27b8 | stack - 0x2a00 | x20 | x8 | x9
  let mut v218: *mut u64; // stack - 0x29e0 | x26
  let mut v219: i64; // stack - 0x29d8 | x9
  let mut v220: u8; // stack - 0x2669 | stack - 0x2679 | stack - 0x26c9 | stack - 0x2740 | stack - 0x29c0
  let mut v221: [u8; 7]; // stack - 0x2668 | stack - 0x273f | stack - 0x29bf
  let mut v222: u8; // stack - 0x2661 | stack - 0x2681 | stack - 0x26c1 | stack - 0x26e1 | stack - 0x2738 | stack - 0x29b8
  let mut v223: [u8; 7]; // stack - 0x2660 | stack - 0x29b7
  let mut v224: u64; // d0 | d2 | stack - 0x2659 | stack - 0x27e0 | stack - 0x29b0 | x8
  let mut v225: u8; // stack - 0x2651 | stack - 0x26b1 | stack - 0x29a8
  let mut v226: [u8; 7]; // stack - 0x2650 | stack - 0x29a7
  let mut v227: u8; // stack - 0x2649 | stack - 0x29a0
  let mut v228: [u8; 7]; // stack - 0x2648 | stack - 0x299f
  let mut v229: u8; // stack - 0x2641 | stack - 0x2998
  let mut v230: [u8; 7]; // stack - 0x2640 | stack - 0x2997
  let mut v231: u8; // stack - 0x2639 | stack - 0x2990
  let mut v232: [u8; 7]; // stack - 0x2638 | stack - 0x298f
  let mut v233: u8; // stack - 0x2988
  let mut v234: [u8; 7]; // stack - 0x2987
  let mut v235: u64; // d0 | q0 | q1 | stack - 0x2629 | stack - 0x2640 | stack - 0x27e8 | stack - 0x2980 | x9
  let mut v236: u8; // stack - 0x2978
  let mut v237: [u8; 7]; // stack - 0x2977
  let mut v238: u64; // d1 | q0 | stack - 0x2619 | stack - 0x2970
  let mut v239: u8; // stack - 0x2861 | stack - 0x2968
  let mut v240: [u8; 7]; // stack - 0x2860 | stack - 0x2967
  let mut v241: u8; // stack - 0x2859 | stack - 0x2960
  let mut v242: u64; // q0 | stack - 0x2858 | stack - 0x295f
  let mut v243: u64; // d0 | stack - 0x2850 | stack - 0x2957
  let mut v244: u64; // q0 | stack - 0x2848 | stack - 0x294f
  let mut v245: u64; // d2 | stack - 0x2840 | stack - 0x2947
  let mut v246: [u8; 7]; // stack - 0x2838 | stack - 0x293f
  let mut v247: u8; // stack - 0x2831 | stack - 0x2938
  let mut v248: [u8; 7]; // stack - 0x2830 | stack - 0x2937
  let mut v249: u64; // q0 | stack - 0x2829 | stack - 0x2930
  let mut v250: [u8; 16]; // q0 | q2 | stack - 0x28b0 | stack - 0x29b7
  let mut v251: u64; // d0 | d3 | stack - 0x28a0 | stack - 0x29a7
  let mut v252: u64; // q0 | q3 | stack - 0x2898 | stack - 0x299f
  let mut v253: u64; // d0 | stack - 0x26c7 | stack - 0x2890 | stack - 0x2997
  let mut v254: u64; // q0 | stack - 0x26bf | stack - 0x2888 | stack - 0x298f
  let mut v255: u64; // d1 | stack - 0x26b7 | stack - 0x2880
  let mut v256: u64; // q1 | stack - 0x26af | stack - 0x2878
  let mut v257: u64; // d0 | d2 | stack - 0x26a7 | stack - 0x2870
  let mut v258: [u8; 7]; // stack - 0x269f | stack - 0x2868
  let mut v259: u8; // stack - 0x2861
  let mut v260: [u8; 7]; // stack - 0x2860
  let mut v261: u8; // stack - 0x2859
  let mut v262: u64; // q0 | stack - 0x2858
  let mut v263: u64; // d0 | stack - 0x2850
  let mut v264: u64; // q0 | stack - 0x2848
  let mut v265: u64; // d1 | d2 | stack - 0x2840
  let mut v266: [u8; 7]; // stack - 0x2838
  let mut v267: u8; // stack - 0x2831
  let mut v268: [u8; 7]; // stack - 0x2830
  let mut v269: u64; // q0 | stack - 0x2829
  let mut v270: *mut u64; // stack - 0x2810 | x21 | x8
  let mut v271: *mut u64; // stack - 0x2808 | x1 | x2 | x27 | x8
  let mut v272: [u8; 16]; // d0 | q0 | q1 | stack - 0x27f0 | stack - 0x29c0
  let mut v273: [u8; 16]; // d0 | q0 | q2 | stack - 0x27e0 | x8
  let mut v274: u64; // q1 | stack - 0x2611 | stack - 0x27d0 | stack - 0x2968 | x10 | x8 | x9
  let mut v275: i64; // stack - 0x27b8 | x20 | x8 | x9
  let mut v276: u64; // stack - 0x27b0
  let mut v277: *mut u64; // stack - 0x27a0 | x20 | x8
  let mut v278: *mut u64; // stack - 0x2798 | x19 | x20 | x8
  let mut v279: u64; // d0 | d2 | stack - 0x2790
  let mut v280: u64; // q0 | q2 | stack - 0x2788
  let mut v281: u64; // d1 | stack - 0x2780
  let mut v282: u64; // q1 | stack - 0x2778
  let mut v283: u64; // d2 | stack - 0x2770
  let mut v284: [u8; 7]; // stack - 0x2768
  let mut v285: u8; // stack - 0x2761
  let mut v286: [u8; 7]; // stack - 0x2760
  let mut v287: u64; // d0 | d1 | stack - 0x2750 | stack - 0x29d0 | x9
  let mut v288: u8; // stack - 0x2748 | stack - 0x29c8 | w9
  let mut v289: [u8; 7]; // stack - 0x2747 | stack - 0x29c7
  let mut v290: u8; // stack - 0x2740 | stack - 0x29c0
  let mut v291: [u8; 7]; // stack - 0x273f | stack - 0x29bf
  let mut v292: u8; // stack - 0x2738 | stack - 0x29b8
  let mut v293: i32; // stack - 0x2737 | w13
  let mut v294: [u8; 3]; // stack - 0x2733
  let mut v295: u64; // d0 | d2 | stack - 0x2730 | stack - 0x2790
  let mut v296: u64; // q0 | q2 | stack - 0x2728 | stack - 0x2788
  let mut v297: u64; // d1 | stack - 0x2720 | stack - 0x2780
  let mut v298: u64; // q1 | stack - 0x2718 | stack - 0x2778
  let mut v299: u64; // d0 | d2 | stack - 0x2710 | stack - 0x2770
  let mut v300: [u8; 7]; // stack - 0x2708 | stack - 0x2768
  let mut v301: u8; // stack - 0x2701 | stack - 0x2761
  let mut v302: [u8; 7]; // stack - 0x2700 | stack - 0x2760
  let mut v303: [u8; 6]; // stack - 0x2687 | stack - 0x26e7
  let mut v304: u8; // stack - 0x2681 | stack - 0x26e1
  let mut v305: u8; // stack - 0x26e0
  let mut v306: [u8; 6]; // stack - 0x26df
  let mut v307: u8; // stack - 0x2679 | stack - 0x2690 | stack - 0x26d9 | w9
  let mut v308: u8; // stack - 0x268f | stack - 0x26d8 | w28
  let mut v309: i32; // stack - 0x26d7 | w13
  let mut v310: u16; // stack - 0x26d3
  let mut v311: u8; // stack - 0x2671 | stack - 0x2688 | stack - 0x26d1 | stack - 0x29c8
  let mut v312: u8; // stack - 0x26d0 | w10
  let mut v313: u8; // stack - 0x26cf | w10
  let mut v314: [u8; 5]; // stack - 0x26ce
  let mut v315: u8; // stack - 0x2669 | stack - 0x26c9 | stack - 0x29c0
  let mut v316: u8; // stack - 0x26c8
  let mut v317: [u8; 6]; // stack - 0x26c7
  let mut v318: u8; // stack - 0x2661 | stack - 0x26c1 | stack - 0x29b8
  let mut v319: u8; // stack - 0x26c0
  let mut v320: [u8; 6]; // stack - 0x26bf
  let mut v321: u8; // stack - 0x2659 | stack - 0x26b9
  let mut v322: u8; // stack - 0x26b8 | w10
  let mut v323: [u8; 6]; // stack - 0x26b7
  let mut v324: u8; // stack - 0x2651 | stack - 0x26b1 | stack - 0x29a8
  let mut v325: u8; // stack - 0x26b0
  let mut v326: [u8; 6]; // stack - 0x26af
  let mut v327: u16; // stack - 0x26a9
  let mut v328: i32; // stack - 0x26a7 | w14
  let mut v329: u16; // stack - 0x26a3
  let mut v330: u8; // stack - 0x26a1
  let mut v331: u8; // stack - 0x26a0 | w10
  let mut v332: [u8; 7]; // stack - 0x269f
  let mut v333: u32; // stack - 0x2698 | w10
  let mut v334: u32; // stack - 0x2694
  let mut v335: [u8; 6]; // stack - 0x2687 | stack - 0x26e7 | stack - 0x29ce
  let mut v336: u8; // stack - 0x2681 | stack - 0x26e1 | stack - 0x29c8 | w8
  let mut v337: u32; // stack - 0x2680
  let mut v338: u32; // stack - 0x267c | stack - 0x2690 | stack - 0x26d9 | w9
  let mut v339: u32; // stack - 0x2678
  let mut v340: u32; // stack - 0x2674
  let mut v341: [u8; 7]; // stack - 0x2670 | stack - 0x29b7 | stack - 0x29c7
  let mut v342: u8; // stack - 0x2669 | stack - 0x26c9 | stack - 0x29c0
  let mut v343: [u8; 7]; // stack - 0x2668 | stack - 0x29bf
  let mut v344: u8; // stack - 0x2661 | stack - 0x26c1 | stack - 0x29b8
  let mut v345: [u8; 7]; // stack - 0x2660 | stack - 0x29b7
  let mut v346: u8; // stack - 0x2659 | stack - 0x26b9
  let mut v347: [u8; 7]; // stack - 0x2658
  let mut v348: u8; // stack - 0x2651 | stack - 0x26b1 | stack - 0x29a8
  let mut v349: [u8; 7]; // stack - 0x2650 | stack - 0x29a7
  let mut v350: u8; // stack - 0x2649 | stack - 0x29a0
  let mut v351: [u8; 7]; // stack - 0x2648 | stack - 0x299f
  let mut v352: u8; // stack - 0x2641 | stack - 0x2998
  let mut v353: [u8; 7]; // stack - 0x2640 | stack - 0x2997
  let mut v354: u8; // stack - 0x2639 | stack - 0x2990
  let mut v355: [u8; 7]; // stack - 0x2638 | stack - 0x298f
  let mut v356: u64; // d0 | d1 | q1 | stack - 0x2631 | stack - 0x27f0 | stack - 0x2988
  let mut v357: u64; // d0 | q0 | q1 | stack - 0x2629 | stack - 0x27e8 | stack - 0x2980
  let mut v358: u64; // d0 | q0 | stack - 0x2621 | stack - 0x2978
  let mut v359: u8; // stack - 0x2619
  let mut v360: u8; // stack - 0x2618
  let mut v361: [u8; 6]; // stack - 0x2617
  let mut v362: u64; // q1 | stack - 0x2611 | stack - 0x27d0 | stack - 0x2968 | x10 | x8
  let mut v363: u8; // stack - 0x25b8
  let mut v364: *mut u8; // stack - 0x2528
  let mut v365: u32; // stack - 0x2520 | w8
  let mut v366: u64; // stack - 0x2060
  let mut v367: u32; // stack - 0x1378
  let mut v368: u64; // stack - 0x1060
  
  v368 = 0;
  v366 = 0;
  v213 = 0;
  if *((__RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 as i64 + 200) + 0x1318) as *mut i32) != 0 {
    return;
  }
  if *((__RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 as i64 + 0x78) + 0x1318) as *mut i32) == 0 {
    return;
  }
  v178 = *((a0 as i64 + 0x98) as *mut *mut i64);
  if *((a0 as i64 + 0x80) as *mut i64) != 0 { // branch-flip
    if v178 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105c421a4 */ panic!("kuna: unstructured goto to label_105c421a4");
    }
    v176 = b'\0';
    v178 = (a0 as i64 + 0x80) as *mut i64;
  }
  else {
    v176 = 0x1;
    if v178 == core::ptr::null_mut__ {
      v176 = 0x2;
    }
  }
  v197 = &mut v153;
  v339 = 0;
  v338 = (((a0 as i64 + 0x78) as u64) >> 0x20) as u32;
  v337 = (a0 as i64 + 0x78) as u32;
  v22 = 0;
  v31 = 0;
  v3 = 0;
  v336 = ((v178 as u64) >> 0x38) as u8;
  v335 = ((v178 as u64) >> 8) as [u8; 6];
  v158 = v178 as u8;
  v188 = &mut v153;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v153);
  memcpy(&mut v154,&mut v153,0x120);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2E_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB47_5BTreeBU_NtNtBZ_7storage16StorageAllocatorE4iter0EEE9from_iterBZ_(&mut v155,&mut v154);
  v214 = v219 * 0x98;
  v157 = core::ptr::null_mut__;
  v270 = 0x8 as *mut u64;
  v271 = core::ptr::null_mut__;
  v213 = v219;
  v215 = v218;
  if v219 != 0 {
    v190 = &mut v156;
    v199 = v214;
    v180 = v218;
    loop {
      v197 = &mut v153;
      v200 = v180[4];
      v202 = v180[5];
      v164 = ((v202 as u64) >> 8) as [u8; 7];
      v160 = v202 as u8;
      v168 = v180[6];
      v203 = v180[7];
      v27 = *(&mut v180[6] as *mut [u8; 9]);
      v221 = ((v168 as u64) >> 8) as [u8; 7];
      v220 = v168 as u8;
      v223 = ((v203 as u64) >> 8) as [u8; 7];
      v222 = v203 as u8;
      v170 = v180[8];
      v204 = v180[9];
      v28 = *(&mut v180[8] as *mut [u8; 9]);
      v226 = ((v204 as u64) >> 8) as [u8; 7];
      v225 = v204 as u8;
      v179 = v180[10];
      v228 = ((v179 as u64) >> 8) as [u8; 7];
      v227 = v179 as u8;
      v186 = v180[0xc];
      v26 = *(&mut v180[0xc] as *mut [u8; 9]);
      v230 = ((v186 as u64) >> 8) as [u8; 7];
      v229 = v186 as u8;
      v232 = ((v180[0xd] as u64) >> 8) as [u8; 7];
      v231 = v180[0xd] as u8;
      v356 = *(*(&mut v180[0xe] as *mut [u8; 16]) as *mut u64);
      v357 = v180[0xf];
      v19._0_16_ = *(&mut v180[0xe] as *mut [u8; 16]);
      v234 = ((v356 as u64) >> 8) as [u8; 7];
      v233 = v356 as u8;
      v358 = v180[0x10];
      v205 = v180[0x11];
      v237 = ((v358 as u64) >> 8) as [u8; 7];
      v236 = v358 as u8;
      v362 = v180[0x12];
      v240 = (v362 >> 8) as [u8; 7];
      v239 = v362 as u8;
      v186 = *v180;
      v3 = *(&mut v180[1] as *mut u8);
      v187 = v180[3];
      v338._0_3_ = ((v187 as u64) >> 0x28) as [u8; 3];
      v337 = ((v187 as u64) >> 8) as u32;
      v167 = *((v180 as i64 + 9) as *mut *mut u64);
      v206 = *((v180 as i64 + 0x11) as *mut u64);
      v336 = ((v206 as u64) >> 0x38) as u8;
      v74 = v336;
      v335 = ((v206 as u64) >> 8) as [u8; 6];
      v100 = v335;
      v158 = v206 as u8;
      v347 = (v170 >> 8) as [u8; 7];
      v346 = v170 as u8;
      v340._0_3_ = ((v200 as u64) >> 0x28) as [u8; 3];
      v339 = ((v200 as u64) >> 8) as u32;
      v338._3_1_ = v200 as u8;
      v4 = v338._3_1_;
      v340 = CONCAT13(v160,v340 as [u8; 3]);
      v361 = ((v205 as u64) >> 0x10) as [u8; 6];
      v360 = ((v205 as u64) >> 8) as u8;
      v359 = v205 as u8;
      v326 = ((v204 as u64) >> 0x10) as [u8; 6];
      v325 = ((v204 as u64) >> 8) as u8;
      v329 = ((v179 as u64) >> 0x30) as u16;
      v328 = ((v179 as u64) >> 0x10) as i32;
      v327 = v179 as u16;
      v315 = v220;
      v314 = ((v202 as u64) >> 0x18) as [u8; 5];
      v313 = ((v202 as u64) >> 0x10) as u8;
      v312 = ((v202 as u64) >> 8) as u8;
      v318 = v222;
      v317 = ((v168 as u64) >> 0x10) as [u8; 6];
      v316 = ((v168 as u64) >> 8) as u8;
      v324 = v225;
      v25 = (v170 >> 0x10) as [u8; 6];
      v176 = (v170 >> 8) as u8;
      v24 = v346;
      v321 = v346;
      v23 = ((v203 as u64) >> 0x10) as [u8; 6];
      v22 = ((v203 as u64) >> 8) as u8;
      v307 = v338._3_1_;
      v306 = (CONCAT44(v338,v337) >> 8) as [u8; 6];
      v305 = ((v187 as u64) >> 8) as u8;
      v311 = v160;
      v310 = ((v200 as u64) >> 0x30) as u16;
      v309 = (CONCAT44(v340,v339) >> 8) as i32;
      v308 = ((v200 as u64) >> 8) as u8;
      v30 = v308;
      v20._9_7_ = v232;
      v20._0_9_ = v26;
      v21[9] = v360;
      v21._0_9_ = *(&mut v180[0x10] as *mut [u8; 9]);
      v21._10_6_ = v361;
      if v3 == 2 {
        break;
      }
      v154._2_6_ = ((v186 as u64) >> 0x10) as [u8; 6];
      v154._1_1_ = ((v186 as u64) >> 8) as u8;
      v154._0_1_ = v186 as u8;
      v16 = v206 as [u8; 7];
      v220 = ((v167 as u64) >> 0x38) as u8;
      v164 = SUB87(v167,0);
      v223 = (CONCAT62(v306,CONCAT11(v305,v336)) >> 8) as [u8; 7];
      v222 = v336;
      v17[9] = v22;
      v17._0_9_ = v27;
      v17._10_6_ = v23;
      v153._7_1_ = ((v200 as u64) >> 0x38) as u8;
      v153._2_5_ = CONCAT24(v310,v309) as [u8; 5];
      v336 = ((v202 as u64) >> 0x38) as u8;
      v335 = ((v202 as u64) >> 8) as [u8; 6];
      v340 = ((v203 as u64) >> 0x20) as u32;
      v339 = SUB164(v17._0_16_,8);
      v338 = ((v27 as [u8; 9]) >> 0x20) as i32;
      v337 = v27 as i32;
      v18[9] = v325;
      v18._0_9_ = v28;
      v18._10_6_ = v326;
      v344 = ((v204 as u64) >> 0x38) as u8;
      v343 = SUB167(v18._0_16_,8);
      v342 = ((v28 as [u8; 9]) >> 0x38) as u8;
      v341 = v28 as [u8; 7];
      v346 = ((v179 as u64) >> 0x38) as u8;
      v345 = v179 as [u8; 7];
      v159[0] = v26 as u8;
      v177 = v159[0] as u32;
      if v4 != b'\0' { // branch-flip
        if v4 != 0x1 { // branch-flip
          if v159[0] != 2 {
// label_105c41358:
            v153._7_1_ = ((&mut v154 as u64) >> 0x38) as u8;
            v153._2_5_ = ((&mut v154 as u64) >> 0x10) as [u8; 5];
            v153._1_1_ = ((&mut v154 as u64) >> 8) as u8;
            v153._0_1_ = &mut v154 as u8;
            v336 = 0;
            v335 = 0x1062bf5;
            v158 = 0x14;
            v167 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v153) as *mut u64;
            v216 = 0xffffffffffffffff as *mut u64;
            /* kuna: unstructured goto to label_105c41c28 */ panic!("kuna: unstructured goto to label_105c41c28");
          }
        }
        else {
          if v159[0] != 1 {
            if v159[0] != 2 {
              /* kuna: unstructured goto to label_105c41358 */ panic!("kuna: unstructured goto to label_105c41358");
            }
            /* kuna: unstructured goto to label_105c4123c */ panic!("kuna: unstructured goto to label_105c4123c");
          }
          v159[1] = ((v26 as [u8; 9]) >> 8) as u8;
          v78 = v159[1];
          v197 = (v159[1] as u64) as *mut u64;
          v170 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v158,&mut v159[8]);
          if v170 & 0xff != 0 {
            if v170 as u32 & 0xff == 0xfe {
              /* kuna: unstructured goto to label_105c421cc */ panic!("kuna: unstructured goto to label_105c421cc");
            }
            v177 = (v170 as u8) as u32;
            if 1 <= v177 {
              /* kuna: unstructured goto to label_105c41358 */ panic!("kuna: unstructured goto to label_105c41358");
            }
            /* kuna: unstructured goto to label_105c41250 */ panic!("kuna: unstructured goto to label_105c41250");
          }
          if v30 != 0 { // branch-flip
            if v78 & 1 == 0 {
              /* kuna: unstructured goto to label_105c4123c */ panic!("kuna: unstructured goto to label_105c4123c");
            }
          }
          else if v78 & 1 != 0 {
            /* kuna: unstructured goto to label_105c41358 */ panic!("kuna: unstructured goto to label_105c41358");
          }
        }
        v177 = 0;
      }
      else if v159[0] != 0 {
// label_105c4123c:
        v177 = 0xff;
      }
// label_105c41250:
      v167 = v271;
      if v177 & 0xff != 0 {
        v338._0_3_ = ((v164 as [u8; 7]) >> 0x20) as [u8; 3];
        v337 = v164 as u32;
        v336 = v160;
        v341 = v223;
        v340 = CONCAT13(v222,((v221 as [u8; 7]) >> 0x20) as [u8; 3]);
        v29 = v221 as u32;
        v338 = CONCAT13(v220,v338 as [u8; 3]);
        if v271 == v157 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v157);
        }
        v172 = &mut v270[v167 as i64 * 0xc];
        *v172 = CONCAT26(v310,CONCAT42(v309,CONCAT11(v308,v307)));
        v172[1] = CONCAT53(v314,CONCAT12(v313,CONCAT11(v312,v311)));
        v172[2] = CONCAT62(v317,CONCAT11(v316,v315));
        v172[3] = CONCAT62(v320,CONCAT11(v319,v318));
        v172[4] = CONCAT62(v323,CONCAT11(v322,v321));
        v172[5] = CONCAT62(v326,CONCAT11(v325,v324));
        v172[6] = CONCAT26(v329,CONCAT42(v328,v327));
        *(&mut v172[7] as *mut u8) = 1;
        *((v172 as i64 + 0x39) as *mut u64) = CONCAT17(v153._7_1_,CONCAT52(v153._2_5_,CONCAT11(v153._1_1_,v153 as u8)));
        *((v172 as i64 + 0x41) as *mut u64) = CONCAT17(v336,CONCAT61(v335,v158));
        v172[0xb] = CONCAT71(v341,v340._3_1_);
        *((v172 as i64 + 0x49) as *mut u64) = CONCAT44(v338,v337);
        *((v172 as i64 + 0x51) as *mut u64) = CONCAT44(v340,v339);
        v338._0_3_ = ((v164 as [u8; 7]) >> 0x20) as [u8; 3];
        v337 = v164 as u32;
        v336 = v160;
        v335 = v154._2_6_;
        v172 = (v167 as i64 + 1) as *mut u64;
        v341 = v223;
        v340 = CONCAT13(v222,((v221 as [u8; 7]) >> 0x20) as [u8; 3]);
        v339 = v221 as i32;
        v338 = CONCAT13(v220,v338 as [u8; 3]);
        if v172 == v157 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdB1R_ENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v157);
        }
        v172 = &mut v270[v172 as i64 * 0xc];
        *v172 = v159._0_8_;
        v172[1] = v159._8_8_;
        v172[2] = v272._0_8_;
        v172[3] = v272._8_8_;
        v172[4] = v273._0_8_;
        v172[5] = v273._8_8_;
        v172[6] = v274;
        *(&mut v172[7] as *mut u8) = 0;
        *((v172 as i64 + 0x39) as *mut u64) = CONCAT17(v153._7_1_,CONCAT52(v153._2_5_,CONCAT11(v153._1_1_,v153 as u8)));
        *((v172 as i64 + 0x41) as *mut u64) = CONCAT17(v336,CONCAT61(v335,v158));
        v19._4_4_ = v338;
        v19._0_4_ = v337;
        v19._8_4_ = v339;
        v19._12_4_ = v340;
        *((v172 as i64 + 0x49) as *mut [u8; 16]) = v19._0_16_;
        v172[0xb] = CONCAT71(v341,v340._3_1_);
        v167 = (v167 as i64 + 2) as *mut u64;
      }
      v180 = &mut v180[0x13];
      v199 -= 0x98;
      if !(v199 != 0) {
        break;
      }
    }
    v190 = v270;
    v197 = &mut v153;
    v154._2_6_ = ((a0 as u64) >> 0x10) as [u8; 6];
    v154._1_1_ = ((a0 as u64) >> 8) as u8;
    v154._0_1_ = a0 as u8;
    v153._7_1_ = ((&mut v154 as u64) >> 0x38) as u8;
    v153._2_5_ = ((&mut v154 as u64) >> 0x10) as [u8; 5];
    v153._1_1_ = ((&mut v154 as u64) >> 8) as u8;
    v153._0_1_ = &mut v154 as u8;
    if (0x2 as *mut u64) <= v271 {
      v188 = v271;
      if (0x15 as *mut u64) <= v271 {
        /* kuna: unstructured goto to label_105c421e4 */ panic!("kuna: unstructured goto to label_105c421e4");
      }
      v199 = v271 as i64 * 0x60 + -0x60;
      v188 = v270;
      loop {
        v188 = &mut v188[0xc];
        __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort11insert_tailTINtNtCs3D23YHuNlAj_7deltadb4seal14SealedBoundaryNtNtB1e_5delta7DeltaIdEbB1V_ENCINvMNtCshxvaOLs88l5_5alloc5sliceSB18_7sort_byNCINvMs6_NtB1e_14fragment_indexINtB3i_13FragmentIndexB1V_NtNtB1e_7storage16StorageAllocatorE27rebuild_effective_seal_runsINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterINtB1c_21IndexedSealedIntervalB1V_EENCNvB3e_26ensure_effective_seal_runs0EE0E0EB1e_(v190,v188,&mut v154);
        v199 -= 0x60;
        if !(v199 != 0) {
          break;
        }
      }
    }
  }
// label_105c413f0:
  v163 = 0;
  v276 = 0;
  v167 = 0x8 as *mut u64;
  v162 = core::ptr::null_mut__;
  v277 = 0x8 as *mut u64;
  v278 = core::ptr::null_mut__;
  if v271 != core::ptr::null_mut__ {
    v180 = (&mut v154 as u64 | 1) as *mut u64;
    v181 = (&mut v153 as u64 | 1) as *mut u64;
    v176 = 0xff;
    v188 = core::ptr::null_mut__;
// label_105c41470:
    v30 = v153._1_1_;
    v3 = v154._1_1_;
    v189 = &mut v270[v188 as i64 * 0xc];
    v4 = *(v189 as *mut u8);
    v179 = *((v189 as i64 + 1) as *mut u64);
    v186 = *((v189 as i64 + 9) as *mut u64);
    v187 = *((v189 as i64 + 0x11) as *mut u64);
    v200 = *((v189 as i64 + 0x19) as *mut u64);
    v284 = SUB167(*((v189 as i64 + 0x21) as *mut [u8; 16]),8);
    v283 = SUB168(*((v189 as i64 + 0x21) as *mut [u8; 16]),0);
    v286 = (v189[6] >> 8) as [u8; 7];
    v285 = v189[6] as u8;
    v172 = v188;
    if v176 != 0xff {
      v13._8_8_ = v298;
      v13._0_8_ = v297;
      *v180 = v295;
      v180[1] = v296;
      *(&mut v180[2] as *mut [u8; 16]) = v13._0_16_;
      v180[4] = v299;
      v180[5] = CONCAT17(v301,v300);
      *((v180 as i64 + 0x2f) as *mut u64) = CONCAT71(v302,v301);
      v168 = *((v189 as i64 + 9) as *mut u64);
      *v181 = *((v189 as i64 + 1) as *mut u64);
      v181[1] = v168;
      v168 = *((v189 as i64 + 0x19) as *mut u64);
      v181[2] = *((v189 as i64 + 0x11) as *mut u64);
      v181[3] = v168;
      *(&mut v181[4] as *mut [u8; 16]) = *((v189 as i64 + 0x21) as *mut [u8; 16]);
      *((v181 as i64 + 0x2f) as *mut u64) = v189[6];
      v154._0_1_ = v176;
      if v176 == b'\0' {
        if v4 != b'\0' {
          /* kuna: unstructured goto to label_105c41560 */ panic!("kuna: unstructured goto to label_105c41560");
        }
        /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
      }
      if (v176 != 0x1 || (v4 == b'\0')) {
        /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
      }
      if v4 == 0x2 {
// label_105c41560:
        v3 = v153._1_1_;
        v175 = v278;
        v189 = v277;
        if v163 == 0 {
          /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
        }
        while v198 != 0 {
          v199 = *((v199 + *((v199 + 0x1c2) as *mut u16) as u64 * 8 + 0x1c8) as *mut i64);
          v198 -= 1;
        }
        if *((v199 + 0x1c2) as *mut u16) == 0 {
          /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
        }
        v199 += *((v199 + 0x1c2) as *mut u16) as u64 * 0x20;
        if (v199 + -0x20) as *mut [u8; 16] == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
        }
        v20._0_16_ = *((v199 + -0x20) as *mut [u8; 16]);
        v179 = *((v199 + -8) as *mut u64);
        v289 = SUB167(v20._0_16_,9);
        v288 = SUB161(v20._0_16_,8);
        v287 = SUB168(v20._0_16_,0);
        v291 = ((*((v199 + -0x10) as *mut u64) as u64) >> 8) as [u8; 7];
        v290 = *((v199 + -0x10) as *mut u64) as u8;
        v294 = ((v179 as u64) >> 0x28) as [u8; 3];
        v293 = ((v179 as u64) >> 8) as i32;
        v292 = v179 as u8;
        v167 = v278;
        if v278 == core::ptr::null_mut__ {
// label_105c417e8:
          if v167 == v162 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v162);
          }
          v189 = &mut v277[v167 as i64 * 0x13];
          *v189 = v287;
          v189[1] = CONCAT71(v289,v288);
          v189[2] = CONCAT71(v291,v290);
          v189[3] = CONCAT35(v294,CONCAT41(v293,v292));
          *(&mut v189[4] as *mut u8) = v176;
          *((v189 as i64 + 0x21) as *mut u64) = v295;
          *((v189 as i64 + 0x29) as *mut u64) = v296;
          *((v189 as i64 + 0x31) as *mut u64) = v297;
          *((v189 as i64 + 0x39) as *mut u64) = v298;
          *((v189 as i64 + 0x41) as *mut u64) = v299;
          *((v189 as i64 + 0x49) as *mut u64) = CONCAT17(v301,v300);
          v189[10] = CONCAT71(v302,v301);
          *(&mut v189[0xb] as *mut u32) = 0;
          *(&mut v189[0xc] as *mut u8) = v4;
          v12._8_7_ = v284;
          v12._0_8_ = v283;
          v12[0xf] = v285;
          *((v189 as i64 + 0x61) as *mut u64) = v279;
          *((v189 as i64 + 0x69) as *mut u64) = v280;
          v189[0x12] = CONCAT71(v286,v285);
          *((v189 as i64 + 0x81) as *mut [u8; 16]) = v12._0_16_;
          *((v189 as i64 + 0x71) as *mut u64) = v281;
          *((v189 as i64 + 0x79) as *mut u64) = v282;
          v189 = (v167 as i64 + 1) as *mut u64;
          /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
        }
        v170 = v277[v278 as i64 * 0x13 + -0x12];
        *v197 = v277[v278 as i64 * 0x13 + -0x13];
        v197[1] = v170;
        *(&mut v197[2] as *mut [u8; 16]) = *(&mut v277[v278 as i64 * 0x13 + -0x11] as *mut [u8; 16]);
        if (CONCAT17(v153._7_1_,CONCAT52(v153._2_5_,CONCAT11(v153._1_1_,v153 as u8))) != v287 || (v158 != v288)) {
          /* kuna: unstructured goto to label_105c417e8 */ panic!("kuna: unstructured goto to label_105c417e8");
        }
        if v158 & 1 == 0 {
          if (*((v197 as i64 + 9) as *mut i64) == CONCAT17(v290,v289) && *((v197 as i64 + 0x11) as *mut i64) == CONCAT17(v292,v291)) && *((v197 as i64 + 0x19) as *mut i32) == v293 {
            /* kuna: unstructured goto to label_105c4174c */ panic!("kuna: unstructured goto to label_105c4174c");
          }
          /* kuna: unstructured goto to label_105c417e8 */ panic!("kuna: unstructured goto to label_105c417e8");
        }
        if *((v197 as i64 + 0x11) as *mut i64) != CONCAT17(v292,v291) || *((v197 as i64 + 9) as *mut i64) != CONCAT17(v290,v289) {
          /* kuna: unstructured goto to label_105c417e8 */ panic!("kuna: unstructured goto to label_105c417e8");
        }
// label_105c4174c:
        v201 = v277[v278 as i64 * 0x13 + -7] as *mut u64;
        v170 = v277[v278 as i64 * 0x13 + -6];
        v304 = (v170 >> 0x38) as u8;
        v303 = (v170 >> 8) as [u8; 6];
        v161 = v170 as u8;
        v170 = v277[v278 as i64 * 0x13 + -5];
        v184 = v277[v278 as i64 * 0x13 + -4];
        v307 = (v170 >> 0x38) as u8;
        v306 = (v170 >> 8) as [u8; 6];
        v305 = v170 as u8;
        v311 = (v184 >> 0x38) as u8;
        v310 = (v184 >> 0x28) as u16;
        v309 = (v184 >> 8) as i32;
        v308 = v184 as u8;
        v170 = v277[v278 as i64 * 0x13 + -3];
        v184 = v277[v278 as i64 * 0x13 + -2];
        v315 = (v170 >> 0x38) as u8;
        v314 = (v170 >> 0x10) as [u8; 5];
        v313 = (v170 >> 8) as u8;
        v312 = v170 as u8;
        v318 = (v184 >> 0x38) as u8;
        v317 = (v184 >> 8) as [u8; 6];
        v316 = v184 as u8;
        v170 = v277[v278 as i64 * 0x13 + -1];
        v321 = (v170 >> 0x38) as u8;
        v320 = (v170 >> 8) as [u8; 6];
        v319 = v170 as u8;
        v14._8_8_ = v298;
        v14._0_8_ = v297;
        *v181 = v295;
        v181[1] = v296;
        *(&mut v181[2] as *mut [u8; 16]) = v14._0_16_;
        v15._8_7_ = v300;
        v15._0_8_ = v299;
        v15[0xf] = v301;
        *(&mut v181[4] as *mut [u8; 16]) = v15._0_16_;
        *((v181 as i64 + 0x2f) as *mut u64) = CONCAT71(v302,v301);
        v156._0_1_ = v201 as u8;
        if v156 as u8 == 0x2 {
// label_105c417e4:
          v167 = v278;
          /* kuna: unstructured goto to label_105c417e8 */ panic!("kuna: unstructured goto to label_105c417e8");
        }
        if v156 as u8 == 0x1 {
          if v176 == 0x1 {
            v156._1_1_ = ((v201 as u64) >> 8) as u8;
            v30 = v156._1_1_;
            v167 = (v156._1_1_ as u64) as *mut u64;
            v190 = (v153._1_1_ as u64) as *mut u64;
            v170 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v161,&mut v158);
            if v170 & 0xff != 0 {
              if v170 as u32 & 0xff != 0xfe {
                /* kuna: unstructured goto to label_105c417e4 */ panic!("kuna: unstructured goto to label_105c417e4");
              }
              /* kuna: unstructured goto to label_105c421cc */ panic!("kuna: unstructured goto to label_105c421cc");
            }
            if v30 == v3 {
              /* kuna: unstructured goto to label_105c41b54 */ panic!("kuna: unstructured goto to label_105c41b54");
            }
          }
          /* kuna: unstructured goto to label_105c417e4 */ panic!("kuna: unstructured goto to label_105c417e4");
        }
        if v176 != b'\0' {
          /* kuna: unstructured goto to label_105c417e4 */ panic!("kuna: unstructured goto to label_105c417e4");
        }
// label_105c41b54:
        v342 = (v189[v175 as i64 * 0x13 + -0xf] >> 0x38) as u8;
        v341 = v189[v175 as i64 * 0x13 + -0xf] as [u8; 7];
        v344 = (v189[v175 as i64 * 0x13 + -0xe] >> 0x38) as u8;
        v343 = v189[v175 as i64 * 0x13 + -0xe] as [u8; 7];
        v350 = (v189[v175 as i64 * 0x13 + -0xb] >> 0x38) as u8;
        v349 = v189[v175 as i64 * 0x13 + -0xb] as [u8; 7];
        v352 = (v189[v175 as i64 * 0x13 + -10] >> 0x38) as u8;
        v351 = v189[v175 as i64 * 0x13 + -10] as [u8; 7];
        v346 = (v189[v175 as i64 * 0x13 + -0xd] >> 0x38) as u8;
        v345 = v189[v175 as i64 * 0x13 + -0xd] as [u8; 7];
        v348 = (v189[v175 as i64 * 0x13 + -0xc] >> 0x38) as u8;
        v347 = v189[v175 as i64 * 0x13 + -0xc] as [u8; 7];
        v170 = v189[v175 as i64 * 0x13 + -9];
        v354 = (v170 >> 0x38) as u8;
        v353 = v170 as [u8; 7];
        v184 = v197[4];
        v192 = v197[5];
        v209 = v197[6];
        v211 = v197[7];
        v226 = (v192 >> 8) as [u8; 7];
        v225 = v192 as u8;
        v228 = (v209 >> 8) as [u8; 7];
        v227 = v209 as u8;
        v230 = (v211 >> 8) as [u8; 7];
        v229 = v211 as u8;
        v195 = v197[8];
        v182 = v197[9];
        v232 = (v195 >> 8) as [u8; 7];
        v231 = v195 as u8;
        v234 = (v182 >> 8) as [u8; 7];
        v233 = v182 as u8;
        v154._2_6_ = (v287 >> 0x10) as [u8; 6];
        v154._1_1_ = (v287 >> 8) as u8;
        v154._0_1_ = v287 as u8;
        v164 = v289;
        v160 = v288;
        v221 = v291;
        v220 = v290;
        v223 = (CONCAT35(v294,CONCAT41(v293,v292)) >> 8) as [u8; 7];
        v222 = v292;
        v189[v175 as i64 * 0x13 + -0xf] = v184;
        v189[v175 as i64 * 0x13 + -0xe] = v192;
        v189[v175 as i64 * 0x13 + -0xd] = v209;
        v189[v175 as i64 * 0x13 + -0xc] = v211;
        v189[v175 as i64 * 0x13 + -0xb] = v195;
        v189[v175 as i64 * 0x13 + -10] = v182;
        v189[v175 as i64 * 0x13 + -9] = v170;
        v189[v175 as i64 * 0x13 + -0x13] = v287;
        v189[v175 as i64 * 0x13 + -0x12] = CONCAT71(v289,v288);
        v189[v175 as i64 * 0x13 + -0x11] = CONCAT71(v291,v290);
        v189[v175 as i64 * 0x13 + -0x10] = CONCAT71(v223,v292);
        *(&mut v189[v175 as i64 * 0x13 + -8] as *mut u32) = 0;
        *(&mut v189[v175 as i64 * 0x13 + -7] as *mut u8) = v4;
        v9._8_8_ = v280;
        v9._0_8_ = v279;
        v189[v175 as i64 * 0x13 + -1] = CONCAT71(v286,v285);
        *((v189 as i64 + v175 as i64 * 0x98 + -0x17) as *mut u64) = v283;
        *((v189 as i64 + v175 as i64 * 0x98 + -0xf) as *mut u64) = CONCAT17(v285,v284);
        *((v189 as i64 + v175 as i64 * 0x98 + -0x27) as *mut u64) = v281;
        *((v189 as i64 + v175 as i64 * 0x98 + -0x1f) as *mut u64) = v282;
        *((v189 as i64 + v175 as i64 * 0x98 + -0x37) as *mut [u8; 16]) = v9._0_16_;
        v175 = v271;
        if v271 > v188 {
          /* kuna: unstructured goto to label_105c41624 */ panic!("kuna: unstructured goto to label_105c41624");
        }
// label_105c41874:
        /* kuna: unstructured goto to label_105c41878 */ panic!("kuna: unstructured goto to label_105c41878");
      }
      v167 = (v154._1_1_ as u64) as *mut u64;
      v170 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v160,&mut v158);
      if v170 & 0xff != 0 {
        if v170 as u32 & 0xff != 0xfe {
          if (v170 as u8) <= 0xff {
            /* kuna: unstructured goto to label_105c41560 */ panic!("kuna: unstructured goto to label_105c41560");
          }
          /* kuna: unstructured goto to label_105c41870 */ panic!("kuna: unstructured goto to label_105c41870");
        }
        /* kuna: unstructured goto to label_105c421cc */ panic!("kuna: unstructured goto to label_105c421cc");
      }
      if (v3 != 0 && (v30 & 1 == 0)) {
        /* kuna: unstructured goto to label_105c41560 */ panic!("kuna: unstructured goto to label_105c41560");
      }
    }
// label_105c41870:
    if v188 >= v175 {
      /* kuna: unstructured goto to label_105c41874 */ panic!("kuna: unstructured goto to label_105c41874");
    }
// label_105c41624:
    v199 = v188 as i64 * 0x60;
    loop {
      v30 = v153._1_1_;
      v2 = (v270 as i64 + v199) as *mut u64;
      v179 = *v2;
      v154._2_6_ = ((v179 as u64) >> 0x10) as [u8; 6];
      v154._1_1_ = ((v179 as u64) >> 8) as u8;
      v3 = v154._1_1_;
      v154._0_1_ = v179 as u8;
      v164 = ((v2[1] as u64) >> 8) as [u8; 7];
      v160 = v2[1] as u8;
      v221 = ((v2[2] as u64) >> 8) as [u8; 7];
      v220 = v2[2] as u8;
      v223 = ((v2[3] as u64) >> 8) as [u8; 7];
      v222 = v2[3] as u8;
      v170 = v2[4];
      v226 = ((v2[5] as u64) >> 8) as [u8; 7];
      v225 = v2[5] as u8;
      v228 = ((v2[6] as u64) >> 8) as [u8; 7];
      v227 = v2[6] as u8;
      v10._8_8_ = v282;
      v10._0_8_ = v281;
      *v181 = v279;
      v181[1] = v280;
      *(&mut v181[2] as *mut [u8; 16]) = v10._0_16_;
      v11._8_7_ = v284;
      v11._0_8_ = v283;
      v11[0xf] = v285;
      *(&mut v181[4] as *mut [u8; 16]) = v11._0_16_;
      *((v181 as i64 + 0x2f) as *mut u64) = CONCAT71(v286,v285);
      if v154 as u8 != 0x2 {
        if v154 as u8 != 0x1 { // branch-flip
          if v4 == b'\0' {
            /* kuna: unstructured goto to label_105c41644 */ panic!("kuna: unstructured goto to label_105c41644");
          }
        }
        else if v4 == 0x1 {
          v167 = (v154._1_1_ as u64) as *mut u64;
          v190 = (v153._1_1_ as u64) as *mut u64;
          v170 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v160,&mut v158);
          v175 = v271;
          if v170 & 0xff != 0 {
            if v170 as u32 & 0xff == 0xfe {
              /* kuna: unstructured goto to label_105c421cc */ panic!("kuna: unstructured goto to label_105c421cc");
            }
            /* kuna: unstructured goto to label_105c41878 */ panic!("kuna: unstructured goto to label_105c41878");
          }
          if v3 == v30 {
            /* kuna: unstructured goto to label_105c41644 */ panic!("kuna: unstructured goto to label_105c41644");
          }
        }
// label_105c41708:
        /* kuna: unstructured goto to label_105c41878 */ panic!("kuna: unstructured goto to label_105c41878");
      }
      if v4 != 0x2 {
        /* kuna: unstructured goto to label_105c41708 */ panic!("kuna: unstructured goto to label_105c41708");
      }
// label_105c41644:
      v172 = (v172 as i64 + 1) as *mut u64;
      v199 += 0x60;
      if !(v172 < v175) {
        break;
      }
    }
// label_105c41878:
    v216 = v188;
    if (v172 < v188 || (v175 < v172)) {
      /* kuna: unstructured goto to label_105c42130 */ panic!("kuna: unstructured goto to label_105c42130");
    }
    if v188 == v172 {
      /* kuna: unstructured goto to label_105c4143c */ panic!("kuna: unstructured goto to label_105c4143c");
    }
    v189 = &mut v270[v172 as i64 * 0xc];
    v197 = &mut v270[v188 as i64 * 0xc];
    loop {
      if *(&mut v197[7] as *mut u8) != 0x1 {
        if v163 == 0 {
          /* kuna: unstructured goto to label_105c4218c */ panic!("kuna: unstructured goto to label_105c4218c");
        }
        v217 = v275;
        v184 = v197[8];
        v3 = *(&mut v197[9] as *mut u8);
        v167 = (v3 as u64) as *mut u64;
        v170 = 0x10;
        v199 = v163;
        if v3 == 0 {
          v170 = 0x14;
        }
        loop {
          v192 = *((v199 + 0x1c2) as *mut u16) as u64;
          v178 = (v199 + 0x160) as *mut i64;
          v193 = (v199 + 9) as *mut ();
          v190 = (v192 << 5) as *mut u64;
          v195 = 0xffffffffffffffff;
          loop {
            if v190 == core::ptr::null_mut__ {
              v190 = core::ptr::null_mut__;
              /* kuna: unstructured goto to label_105c41990 */ panic!("kuna: unstructured goto to label_105c41990");
            }
            v182 = *((v193 as i64 + -9) as *mut u64);
            v1 = v182 < v184;
            if v184 < v182 {
              v176 = 0xff;
            }
            if (v184 == v182 && (v176 = v3 - *((v193 as i64 + -1) as *mut u8), v176 == b'\0')) {
              v166 = memcmp((v197 as i64 + 0x49) as *mut (),v193,v170);
              v1 = 0 < v166;
              if v166 <= -1 {
                v176 = 0xff;
              }
            }
            v193 = (v193 as i64 + 0x20) as *mut ();
            v178 = &mut v178[1];
            v195 += 1;
            v190 = &mut v190[-4];
            if !(v176 == 0x1) {
              break;
            }
          }
          v192 = v195;
          if v176 == b'\0' {
            break;
          }
// label_105c41990:
          if v217 == 0 {
            /* kuna: unstructured goto to label_105c4218c */ panic!("kuna: unstructured goto to label_105c4218c");
          }
          v217 -= 1;
          v199 = *((v199 + v192 * 8 + 0x1c8) as *mut i64);
        }
        v199 = *v178;
        *v178 = v199 + -1;
        if v199 + -1 == 0 {
          __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjE6removeB18_EB1c_(&mut v163,&mut v197[8]);
        }
      }
      v197 = &mut v197[0xc];
      if !(v197 != v189) {
        break;
      }
    }
    if v172 <= v271 {
      v167 = &mut v270[v172 as i64 * 0xc];
      v188 = &mut v270[v188 as i64 * 0xc];
// label_105c41a24:
      if *(&mut v188[7] as *mut u8) & 1 != 0 {
        v20._0_16_ = *(&mut v188[8] as *mut [u8; 16]);
        v164 = SUB167(v20._0_16_,9);
        v160 = SUB161(v20._0_16_,8);
        v3 = v160;
        v154._2_6_ = SUB166(v20._0_16_,2);
        v154._1_1_ = SUB161(v20._0_16_,1);
        v154._0_1_ = SUB161(v20._0_16_,0);
        v221 = (v188[10] >> 8) as [u8; 7];
        v220 = v188[10] as u8;
        v223 = (v188[0xb] >> 8) as [u8; 7];
        v222 = v188[0xb] as u8;
        if v163 != 0 {
          v170 = SUB168(v20._0_16_,0);
          v189 = 0x10 as *mut u64;
          v199 = v275;
          v198 = v163;
          if v160 == 0 {
            v189 = 0x14 as *mut u64;
          }
          loop {
            v195 = *((v198 + 0x1c2) as *mut u16) as u64;
            v193 = (v198 + 9) as *mut ();
            v194 = v195 << 5;
            v184 = 0xffffffffffffffff;
            loop {
              if v194 == 0 {
                /* kuna: unstructured goto to label_105c41ae4 */ panic!("kuna: unstructured goto to label_105c41ae4");
              }
              v192 = *((v193 as i64 + -9) as *mut u64);
              v1 = v192 < v170;
              if v170 < v192 {
                v176 = 0xff;
              }
              if (v170 == v192 && (v176 = v3 - *((v193 as i64 + -1) as *mut u8), v176 == b'\0')) {
                v166 = memcmp(&mut v164,v193,v190 as u64);
                v1 = 0 < v166;
                if v166 <= -1 {
                  v176 = 0xff;
                }
              }
              v193 = (v193 as i64 + 0x20) as *mut ();
              v184 += 1;
              v194 -= 0x20;
              if !(v176 == 0x1) {
                break;
              }
            }
            if v176 == b'\0' {
              v338 = ((v198 as u64) >> 0x20) as u32;
              v337 = v198 as u32;
              v340 = ((v199 as u64) >> 0x20) as u32;
              v339 = v199 as u32;
              v342 = (v184 >> 0x38) as u8;
              v341 = v184 as [u8; 7];
              v344 = ((&mut v163 as u64) >> 0x38) as u8;
              v343 = SUB87(&mut v163,0);
              v158 = 2;
              /* kuna: unstructured goto to label_105c41a04 */ panic!("kuna: unstructured goto to label_105c41a04");
            }
// label_105c41ae4:
            if v199 == 0 {
              /* kuna: unstructured goto to label_105c41b20 */ panic!("kuna: unstructured goto to label_105c41b20");
            }
            v199 -= 1;
            v198 = *((v198 + v195 * 8 + 0x1c8) as *mut i64);
          }
        }
        v20._0_16_ = *(&mut v188[8] as *mut [u8; 16]);
        v336 = SUB161(v20._0_16_,0xf);
        v335 = SUB166(v20._0_16_,9);
        v158 = SUB161(v20._0_16_,8);
        v153._7_1_ = SUB161(v20._0_16_,7);
        v153._2_5_ = SUB165(v20._0_16_,2);
        v153._1_1_ = SUB161(v20._0_16_,1);
        v153._0_1_ = SUB161(v20._0_16_,0);
        v338 = (v188[10] >> 0x20) as u32;
        v337 = v188[10] as u32;
        v340 = (v188[0xb] >> 0x20) as u32;
        v339 = v188[0xb] as u32;
        v342 = ((&mut v163 as u64) >> 0x38) as u8;
        v341 = SUB87(&mut v163,0);
        v344 = 0;
        v343 = 0;
        /* kuna: unstructured goto to label_105c41a04 */ panic!("kuna: unstructured goto to label_105c41a04");
      }
      /* kuna: unstructured goto to label_105c41a18 */ panic!("kuna: unstructured goto to label_105c41a18");
    }
    /* kuna: unstructured goto to label_105c4213c */ panic!("kuna: unstructured goto to label_105c4213c");
  }
  v188 = core::ptr::null_mut__;
  v216 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_105c41c20 */ panic!("kuna: unstructured goto to label_105c41c20");
// label_105c41b20:
  v18._0_16_ = *(&mut v188[8] as *mut [u8; 16]);
  v336 = SUB161(v18._0_16_,0xf);
  v335 = SUB166(v18._0_16_,9);
  v158 = SUB161(v18._0_16_,8);
  v153._7_1_ = SUB161(v18._0_16_,7);
  v153._2_5_ = SUB165(v18._0_16_,2);
  v153._1_1_ = SUB161(v18._0_16_,1);
  v153._0_1_ = SUB161(v18._0_16_,0);
  v338 = (v188[10] >> 0x20) as u32;
  v337 = v188[10] as u32;
  v340 = (v188[0xb] >> 0x20) as u32;
  v339 = v188[0xb] as u32;
  v342 = ((&mut v163 as u64) >> 0x38) as u8;
  v341 = SUB87(&mut v163,0);
  v344 = ((v198 as u64) >> 0x38) as u8;
  v343 = v198 as [u8; 7];
  v346 = 0;
  v345 = 0;
  v348 = (v195 >> 0x38) as u8;
  v347 = v195 as [u8; 7];
// label_105c41a04:
  v178 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjE10or_defaultB1g_(&mut v153) as *mut i64;
  *v178 = *v178 + 1;
// label_105c41a18:
  v197 = &mut v153;
  v188 = &mut v188[0xc];
  if v188 == v167 {
    /* kuna: unstructured goto to label_105c41434 */ panic!("kuna: unstructured goto to label_105c41434");
  }
  /* kuna: unstructured goto to label_105c41a24 */ panic!("kuna: unstructured goto to label_105c41a24");
// label_105c41434:
  v175 = v271;
// label_105c4143c:
  v295 = v279;
  v296 = v280;
  v297 = v281;
  v298 = v282;
  v300 = v284;
  v299 = v283;
  v302 = v286;
  v301 = v285;
  v188 = v172;
  if v175 <= v172 {
    /* kuna: unstructured goto to label_105c41c08 */ panic!("kuna: unstructured goto to label_105c41c08");
  }
  /* kuna: unstructured goto to label_105c41470 */ panic!("kuna: unstructured goto to label_105c41470");
// label_105c41c08:
  v188 = v278;
  v167 = v277;
  v216 = v162;
// label_105c41c20:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&mut v163);
// label_105c41c28:
  if v157 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v270,v157 as i64 * 0x60,8);
  }
  v200 = dat_106fe71f8;
  v187 = dat_106fe71f0;
  v186 = dat_106fe7058;
  v179 = dat_106fe7050;
  v189 = v167;
  v190 = v216;
  if v216 != 0xffffffffffffffff as *mut u64 {
    if v188 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105c42088 */ panic!("kuna: unstructured goto to label_105c42088");
    }
    v197 = &mut v154;
    v190 = 0x1320 as *mut u64;
    v172 = v167;
    loop {
      v196 = v159;
      v189 = *v172 as *mut u64;
      v3 = *(&mut v172[1] as *mut u8);
      v168 = *((v172 as i64 + 0x29) as *mut u64);
      v203 = *((v172 as i64 + 0x31) as *mut u64);
      v205 = *((v172 as i64 + 0x39) as *mut u64);
      v207 = *((v172 as i64 + 0x41) as *mut u64);
      v208 = *((v172 as i64 + 0x49) as *mut u64);
      v210 = *((v172 as i64 + 0x19) as *mut u64);
      v212 = *((v172 as i64 + 0x21) as *mut u64);
      v259 = ((*((v172 as i64 + 0x51) as *mut u64) as u64) >> 0x38) as u8;
      v258 = *((v172 as i64 + 0x51) as *mut u64) as [u8; 7];
      v202 = *((v172 as i64 + 0x69) as *mut u64);
      v204 = *((v172 as i64 + 0x71) as *mut u64);
      v206 = *((v172 as i64 + 0x79) as *mut u64);
      v21._0_16_ = *((v172 as i64 + 0x59) as *mut [u8; 16]);
      v269 = SUB168(*(&mut v172[0x11] as *mut [u8; 16]),8);
      v268 = SUB167(*(&mut v172[0x11] as *mut [u8; 16]),1);
      v267 = ((*((v172 as i64 + 0x81) as *mut u64) as u64) >> 0x38) as u8;
      v266 = *((v172 as i64 + 0x81) as *mut u64) as [u8; 7];
      v262 = SUB168(v21._0_16_,8);
      v261 = SUB161(v21._0_16_,7);
      v260 = SUB167(v21._0_16_,0);
      v20._0_16_ = *((v172 as i64 + 9) as *mut [u8; 16]);
      if v3 == 2 {
        /* kuna: unstructured goto to label_105c42088 */ panic!("kuna: unstructured goto to label_105c42088");
      }
      v319 = ((v168 as u64) >> 0x38) as u8;
      v318 = ((v168 as u64) >> 0x30) as u8;
      v317 = v168 as [u8; 6];
      v322 = ((v203 as u64) >> 0x38) as u8;
      v321 = ((v203 as u64) >> 0x30) as u8;
      v320 = v203 as [u8; 6];
      v325 = ((v205 as u64) >> 0x38) as u8;
      v324 = ((v205 as u64) >> 0x30) as u8;
      v323 = v205 as [u8; 6];
      v327 = ((v207 as u64) >> 0x30) as u16;
      v326 = v207 as [u8; 6];
      v331 = ((v208 as u64) >> 0x38) as u8;
      v330 = ((v208 as u64) >> 0x30) as u8;
      v329 = ((v208 as u64) >> 0x20) as u16;
      v328 = v208 as i32;
      v305 = SUB161(v20._0_16_,7);
      v304 = SUB161(v20._0_16_,6);
      v303 = SUB166(v20._0_16_,0);
      v308 = SUB161(v20._0_16_,0xf);
      v307 = SUB161(v20._0_16_,0xe);
      v306 = SUB166(v20._0_16_,8);
      v334 = SUB164(v21._0_16_,3);
      v333 = CONCAT71(v260,v259) as u32;
      v316 = ((v212 as u64) >> 0x38) as u8;
      v315 = ((v212 as u64) >> 0x30) as u8;
      v314 = ((v212 as u64) >> 8) as [u8; 5];
      v313 = v212 as u8;
      v312 = ((v210 as u64) >> 0x38) as u8;
      v311 = ((v210 as u64) >> 0x30) as u8;
      v310 = ((v210 as u64) >> 0x20) as u16;
      v309 = v210 as i32;
      v337 = 0;
      v367 = 0;
      v336 = ((v200 as u64) >> 0x38) as u8;
      v335 = ((v200 as u64) >> 8) as [u8; 6];
      v158 = v200 as u8;
      v153._7_1_ = ((v187 as u64) >> 0x38) as u8;
      v153._2_5_ = ((v187 as u64) >> 0x10) as [u8; 5];
      v153._1_1_ = ((v187 as u64) >> 8) as u8;
      v153._0_1_ = v187 as u8;
      v168 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_4seal21IndexedSealedIntervalNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&mut v153);
      v183 = *((a0 as i64 + 0xe8) as *mut *mut u8);
      v273._0_8_ = v183 as u64;
      v20._0_16_ = *((a0 as i64 + 200) as *mut [u8; 16]);
      v21._0_16_ = *((a0 as i64 + 0xd8) as *mut [u8; 16]);
      *((a0 as i64 + 200) as *mut u64) = v168;
      *((a0 as i64 + 0xd0) as *mut u64) = 0;
      *((a0 as i64 + 0xe8) as *mut u64) = 0;
      v159._8_8_ = SUB168(v20._0_16_,8);
      if v159._8_8_ != 0 { // branch-flip
        if v183 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105c4214c */ panic!("kuna: unstructured goto to label_105c4214c");
        }
        v176 = b'\0';
        v183 = &mut v159[8];
      }
      else {
        v176 = 0x1;
        if v183 == core::ptr::null_mut__ {
          v176 = 0x2;
        }
      }
      v365 = 0;
      v339 = CONCAT31(v339._1_3_,2);
      v360 = 2;
      v363 = 0xff;
      v22 = 0;
      v31 = 0;
      v30 = 0;
      v336 = ((v183 as u64) >> 0x38) as u8;
      v335 = ((v183 as u64) >> 8) as [u8; 6];
      v158 = v183 as u8;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB1c_7storage16StorageAllocatorE9seek_withB2Z_DINtB1a_19SealedBoundaryOrderB20_EEL_EB1c_(&mut v153,&mut v156,0,a0,0x109931098);
      v169 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v364) as *mut u32;
      if v365 == 0 {
        break;
      }
      v172 = &mut v172[0x13];
      v199 = (v365 as u64) << 3;
      v175 = v165;
      loop {
        v201 = &mut v175[1];
        v184 = *v175;
        v170 = v169[0x4c6] as u64;
        if *v169 & 1 != 0 {
          break;
        }
        if v170 <= v184 {
          /* kuna: unstructured goto to label_105c421bc */ panic!("kuna: unstructured goto to label_105c421bc");
        }
        v169 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut v169[v184 * 2 + 0x4c8]) as *mut u32;
        v199 -= 8;
        v175 = v201;
        if v199 == 0 {
          /* kuna: unstructured goto to label_105c42118 */ panic!("kuna: unstructured goto to label_105c42118");
        }
      }
      if ((v184 < v170 && (v169[v184 * 0x26 + 0x4de] == v333)) && (*(&mut v169[v184 * 0x26 + 0x4d0] as *mut u8) == v312)) {
        if *(&mut v169[v184 * 0x26 + 0x4d0] as *mut u8) != 0x1 { // branch-flip
// label_105c41fcc:
          if (*(&mut v169[v184 * 0x26 + 0x4c8] as *mut *mut u64) == v156 && (*(&mut v169[v184 * 0x26 + 0x4ca] as *mut u8) == v161)) {
            if *(&mut v169[v184 * 0x26 + 0x4ca] as *mut u8) != 0 { // branch-flip
              if *((v169 as i64 + v184 * 0x98 + 0x1331) as *mut i64) == CONCAT17(v308,CONCAT16(v307,v306)) && *((v169 as i64 + v184 * 0x98 + 0x1329) as *mut i64) == CONCAT17(v305,CONCAT16(v304,v303)) {
// label_105c42010:
                v164 = SUB167(v159._0_16_,9);
                v160 = SUB161(v159._0_16_,8);
                v154._2_6_ = SUB166(v159._0_16_,2);
                v154._1_1_ = SUB161(v159._0_16_,1);
                v154._0_1_ = SUB161(v159._0_16_,0);
                v223 = SUB167(v272._0_16_,9);
                v222 = SUB161(v272._0_16_,8);
                v221 = SUB167(v272._0_16_,1);
                v220 = SUB161(v272._0_16_,0);
                v224 = v273._0_8_;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 200);
                v6[1] = v154._1_1_;
                v6[0] = v154 as u8;
                v6._2_6_ = v154._2_6_;
                v6[8] = v160;
                v6._9_7_ = v164;
                v7._1_7_ = v221;
                v7[0] = v220;
                v7[8] = v222;
                v7._9_7_ = v223;
                *((a0 as i64 + 200) as *mut [u8; 16]) = v6._0_16_;
                *((a0 as i64 + 0xd8) as *mut [u8; 16]) = v7._0_16_;
                *((a0 as i64 + 0xe8) as *mut u64) = v224;
                v154._2_6_ = ((&mut v156 as u64) >> 0x10) as [u8; 6];
                v154._1_1_ = ((&mut v156 as u64) >> 8) as u8;
                v154._0_1_ = &mut v156 as u8;
                v164 = 0x105c640;
                v160 = 0x38;
                v179 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109360435,&mut v154);
                v153._7_1_ = ((v179 as u64) >> 0x38) as u8;
                v153._2_5_ = ((v179 as u64) >> 0x10) as [u8; 5];
                v153._1_1_ = ((v179 as u64) >> 8) as u8;
                v153._0_1_ = v179 as u8;
                __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_rebuilt_effective_seal_runs_must_be_unique_,0x2a,&mut v153,0x109931248,0x1099313a8);
                /* kuna: unstructured goto to label_105c42088 */ panic!("kuna: unstructured goto to label_105c42088");
              }
            }
            else if (*((v169 as i64 + v184 * 0x98 + 0x1329) as *mut i64) == CONCAT17(v305,CONCAT16(v304,v303)) && *((v169 as i64 + v184 * 0x98 + 0x1331) as *mut i64) == CONCAT17(v308,CONCAT16(v307,v306))) && *((v169 as i64 + v184 * 0x98 + 0x1339) as *mut i32) == v309 {
              /* kuna: unstructured goto to label_105c42010 */ panic!("kuna: unstructured goto to label_105c42010");
            }
          }
        }
        else if ((*(&mut v169[v184 * 0x26 + 0x4dc] as *mut u8) == v331 && (*(&mut v169[v184 * 0x26 + 0x4d4] as *mut i64) == CONCAT17(v321,CONCAT61(v320,v319)))) && (*(&mut v169[v184 * 0x26 + 0x4d6] as *mut u8) == v322)) {
          if *(&mut v169[v184 * 0x26 + 0x4d6] as *mut u8) != b'\0' { // branch-flip
            if *((v169 as i64 + v184 * 0x98 + 0x1361) as *mut i64) == CONCAT26(v327,v326) && *((v169 as i64 + v184 * 0x98 + 0x1359) as *mut i64) == CONCAT17(v325,CONCAT16(v324,v323)) {
// label_105c41fac:
              if (*(&mut v169[v184 * 0x26 + 0x4d2] as *mut i64) == CONCAT17(v318,CONCAT61(v317,v316)) && (*((v169 as i64 + v184 * 0x98 + 0x1341) as *mut u8) == v313)) {
                /* kuna: unstructured goto to label_105c41fcc */ panic!("kuna: unstructured goto to label_105c41fcc");
              }
            }
          }
          else if (*((v169 as i64 + v184 * 0x98 + 0x1359) as *mut i64) == CONCAT17(v325,CONCAT16(v324,v323)) && *((v169 as i64 + v184 * 0x98 + 0x1361) as *mut i64) == CONCAT26(v327,v326)) && *((v169 as i64 + v184 * 0x98 + 0x1369) as *mut i32) == v328 {
            /* kuna: unstructured goto to label_105c41fac */ panic!("kuna: unstructured goto to label_105c41fac");
          }
        }
      }
      v241 = v261;
      v240 = v260;
      v242 = v262;
      v243 = v263;
      v244 = v264;
      v245 = v265;
      v246 = v266;
      v248 = v268;
      v247 = v267;
      v249 = v269;
      v227 = ((v251 as u64) >> 0x38) as u8;
      v226 = v251 as [u8; 7];
      v229 = ((v252 as u64) >> 0x38) as u8;
      v228 = v252 as [u8; 7];
      v8._8_8_ = v256;
      v8._0_8_ = v255;
      v231 = ((v253 as u64) >> 0x38) as u8;
      v230 = v253 as [u8; 7];
      v233 = ((v254 as u64) >> 0x38) as u8;
      v232 = v254 as [u8; 7];
      v236 = ((v256 as u64) >> 0x38) as u8;
      v235 = SUB168(v8._0_16_,7);
      v234 = v255 as [u8; 7];
      v239 = v259;
      v238 = CONCAT71(v258,((v257 as u64) >> 0x38) as u8);
      v16 = v257 as [u8; 7];
      v225 = SUB161(v250._0_16_,0xf);
      v224 = SUB168(v250._0_16_,7);
      v223 = SUB167(v250._0_16_,0);
      v164 = ((v186 as u64) >> 8) as [u8; 7];
      v160 = v186 as u8;
      v154._2_6_ = ((v179 as u64) >> 0x10) as [u8; 6];
      v154._1_1_ = ((v179 as u64) >> 8) as u8;
      v154._0_1_ = v179 as u8;
      v221 = ((v189 as u64) >> 8) as [u8; 7];
      v220 = SUB81(v189,0);
      __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1b_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB19_17SealedIntervalKeyB1Z_EENtNtB1b_7storage16StorageAllocatorE20extend_with_iteratorB1b_(&mut v153,&mut v154,0x10992d130,a0,0x109931098);
      v164 = SUB167(v159._0_16_,9);
      v160 = SUB161(v159._0_16_,8);
      v154._2_6_ = SUB166(v159._0_16_,2);
      v154._1_1_ = SUB161(v159._0_16_,1);
      v154._0_1_ = SUB161(v159._0_16_,0);
      v223 = SUB167(v272._0_16_,9);
      v222 = SUB161(v272._0_16_,8);
      v221 = SUB167(v272._0_16_,1);
      v220 = SUB161(v272._0_16_,0);
      v224 = v273._0_8_;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(a0 as i64 + 200);
      v5[1] = v154._1_1_;
      v5[0] = v154 as u8;
      v5._2_6_ = v154._2_6_;
      v5[8] = v160;
      v5._9_7_ = v164;
      *((a0 as i64 + 200) as *mut [u8; 16]) = v5._0_16_;
      *((a0 as i64 + 0xd8) as *mut u64) = CONCAT71(v221,v220);
      *((a0 as i64 + 0xe0) as *mut u64) = CONCAT71(v223,v222);
      *((a0 as i64 + 0xe8) as *mut u64) = v224;
      if v172 == &mut v167[v188 as i64 * 0x13] {
        /* kuna: unstructured goto to label_105c42088 */ panic!("kuna: unstructured goto to label_105c42088");
      }
    }
// label_105c42118:
    v20._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
    v172 = SUB168(v20._0_16_,8);
    v188 = SUB168(v20._0_16_,0);
    v167 = v189;
// label_105c42130:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v188,v172);
    v172 = v171;
// label_105c4213c:
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v216,v172);
    v189 = v167;
// label_105c4214c:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
  }
  v153._7_1_ = ((v189 as u64) >> 0x38) as u8;
  v153._2_5_ = ((v189 as u64) >> 0x10) as [u8; 5];
  v153._1_1_ = ((v189 as u64) >> 8) as u8;
  v153._0_1_ = v189 as u8;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_stored_seal_intervals_must_resolve_while_rebuilding_effective_seal_runsrebuilt_effective_seal_runs_must_be_unique_,0x47,&mut v153,0x109931248,0x109931390);
// label_105c4218c:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_a_seal_interval_must_start_before_it_endsfragment_alias_source_range_exceeds_visible_contentfragment_alias_target_range_exceeds_visible_contentfragment_alias_target_range_is_not_fully_covered_by_visible_fragmentsfragment_alias_source_and_target_ranges_have_different_lengthsseal_start_boundary_fragment_is_missing_from_its_baseline_,0x29,0x1099310f0);
// label_105c421a4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
  v170 = v173;
  v184 = v185;
// label_105c421bc:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v184,v170,0x1099301d0);
// label_105c421cc:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
  v188 = v174;
// label_105c421e4:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTINtNtCs3D23YHuNlAj_7deltadb4seal14SealedBoundaryNtNtB15_5delta7DeltaIdEbB1M_ENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCINvMs6_NtB15_14fragment_indexINtB38_13FragmentIndexB1M_NtNtB15_7storage16StorageAllocatorE27rebuild_effective_seal_runsINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterINtB13_21IndexedSealedIntervalB1M_EENCNvB34_26ensure_effective_seal_runs0EE0E0INtNtB2n_3vec3VecBZ_EEB15_(v190,v188,&mut v153);
  /* kuna: unstructured goto to label_105c413f0 */ panic!("kuna: unstructured goto to label_105c413f0");
// label_105c42088:
  if v216 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v167,v216 as i64 * 0x98,8);
  }
  if v213 != 0 {
    v191 = (v215 as i64 + 9) as *mut [u8; 16];
    loop {
      v3 = v191[-1][0xf];
      if v3 == 2 {
        break;
      }
      v179 = *(&mut v191[-1][7] as *mut u64);
      v153._7_1_ = ((v179 as u64) >> 0x38) as u8;
      v153._2_5_ = ((v179 as u64) >> 0x10) as [u8; 5];
      v153._1_1_ = ((v179 as u64) >> 8) as u8;
      v153._0_1_ = v179 as u8;
      v20._0_16_ = *v191;
      v338 = SUB164(v20._0_16_,0xb);
      v337 = SUB164(v20._0_16_,7);
      v336 = SUB161(v20._0_16_,6);
      v335 = SUB166(v20._0_16_,0);
      v340 = ((*(&mut (*v191)[0xf] as *mut u64) as u64) >> 0x20) as u32;
      v339 = *(&mut (*v191)[0xf] as *mut u64) as u32;
      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23insert_observed_seal_idB7_(a0,&mut v153);
      v191 = &mut v191[9][8] as *mut [u8; 16];
      v214 -= 0x98;
      if !(v214 != 0) {
        break;
      }
    }
  }
  if v155 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v215,v155 * 0x98,8);
    return;
  }
  return;
}