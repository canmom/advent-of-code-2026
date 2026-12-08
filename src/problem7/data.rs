use super::Instruction::{self, *};
use glam::ivec2;

pub static SAMPLE: [(&str, Instruction); 8] = [
    ("A", Exact(ivec2(10606, 13707))),
    (
        "B",
        Relative {
            to: "A",
            offset: ivec2(17, -161),
        },
    ),
    (
        "C",
        Relative {
            to: "D",
            offset: ivec2(-91, 60),
        },
    ),
    ("E", Exact(ivec2(10379, 13888))),
    (
        "G",
        Relative {
            to: "H",
            offset: ivec2(0, -0),
        },
    ),
    ("SHOVEL", Between("F", "C")),
    ("F", Exact(ivec2(9960, 13817))),
    ("D", Between("E", "B")),
];

pub static INSTRUCTIONS: [(&str, Instruction); 791] = [
    (
        "GC",
        Relative {
            to: "GTFRMP",
            offset: ivec2(88, 20),
        },
    ),
    (
        "CJPH",
        Relative {
            to: "TM",
            offset: ivec2(272, -18),
        },
    ),
    ("TGGJ", Between("HGQGK", "GVG")),
    (
        "QQJF",
        Relative {
            to: "MNSVQV",
            offset: ivec2(14, -319),
        },
    ),
    ("RDTKST", Between("GVG", "HGQGK")),
    ("MD", Between("FP", "QQGPGF")),
    ("RSH", Between("FKWMC", "NGG")),
    (
        "CSDB",
        Relative {
            to: "HCWPT",
            offset: ivec2(-277, -189),
        },
    ),
    ("NC", Exact(ivec2(11186, 11277))),
    ("HVTKF", Exact(ivec2(10421, 11190))),
    ("FBJ", Exact(ivec2(14833, 15811))),
    (
        "PCB",
        Relative {
            to: "DKRJND",
            offset: ivec2(-245, -168),
        },
    ),
    ("NHHJ", Between("GSN", "NVP")),
    ("RSPPJ", Between("PJCD", "SPTVJV")),
    (
        "BVQ",
        Relative {
            to: "FN",
            offset: ivec2(127, 121),
        },
    ),
    (
        "VVVB",
        Relative {
            to: "PJCD",
            offset: ivec2(-161, 125),
        },
    ),
    ("QCPCJM", Exact(ivec2(14142, 14978))),
    (
        "N",
        Relative {
            to: "BKHSK",
            offset: ivec2(-9, -90),
        },
    ),
    (
        "WHSM",
        Relative {
            to: "NQQQ",
            offset: ivec2(-63, 62),
        },
    ),
    ("RN", Between("CCFB", "WPNHFS")),
    ("WNBNSC", Between("ST", "DQW")),
    ("CQN", Between("RPR", "CPGDG")),
    ("GKS", Between("JPK", "FKC")),
    (
        "D",
        Relative {
            to: "CHRJV",
            offset: ivec2(165, 80),
        },
    ),
    (
        "KDW",
        Relative {
            to: "MSKPFF",
            offset: ivec2(-4, -13),
        },
    ),
    ("QPNFSH", Between("VTKFP", "WFSJN")),
    (
        "BHC",
        Relative {
            to: "NQQQ",
            offset: ivec2(-63, 62),
        },
    ),
    ("HG", Exact(ivec2(11447, 11066))),
    ("KNK", Between("WKM", "BMRKNT")),
    ("TNN", Between("JPWJM", "CRKCKV")),
    ("P", Between("NNQWN", "KGPMPS")),
    ("BVSS", Between("RVPQK", "CWWBJ")),
    ("FSQ", Between("KHPT", "NPR")),
    ("PHCHHK", Exact(ivec2(13831, 15144))),
    (
        "GFSMPM",
        Relative {
            to: "GCFC",
            offset: ivec2(36, 141),
        },
    ),
    (
        "BDG",
        Relative {
            to: "GQSQ",
            offset: ivec2(-66, 44),
        },
    ),
    (
        "BSVN",
        Relative {
            to: "CGB",
            offset: ivec2(49, 39),
        },
    ),
    ("JD", Between("NWD", "HV")),
    ("HVSS", Between("WKM", "VRDMFB")),
    (
        "HTFQCB",
        Relative {
            to: "NTHQFS",
            offset: ivec2(173, -10),
        },
    ),
    (
        "SCG",
        Relative {
            to: "WFSJN",
            offset: ivec2(-145, 89),
        },
    ),
    (
        "RVP",
        Relative {
            to: "FFFBD",
            offset: ivec2(-8, -58),
        },
    ),
    (
        "STDB",
        Relative {
            to: "FBMBQH",
            offset: ivec2(-60, -335),
        },
    ),
    (
        "RHDSW",
        Relative {
            to: "BFWF",
            offset: ivec2(84, 146),
        },
    ),
    ("V", Exact(ivec2(10216, 11538))),
    (
        "VDMHHH",
        Relative {
            to: "BFVH",
            offset: ivec2(-361, -102),
        },
    ),
    ("KWQ", Between("BST", "PJMWR")),
    ("NQJSM", Between("MWFWW", "QCWDRV")),
    (
        "VS",
        Relative {
            to: "JCM",
            offset: ivec2(331, 143),
        },
    ),
    ("H", Between("VKT", "FRNBR")),
    ("CCJJ", Between("JPWJM", "JM")),
    (
        "CFSVR",
        Relative {
            to: "BSNQPR",
            offset: ivec2(-190, 256),
        },
    ),
    (
        "MCVDB",
        Relative {
            to: "HNBRH",
            offset: ivec2(322, -197),
        },
    ),
    ("KKNH", Between("HR", "JDNWWW")),
    (
        "TN",
        Relative {
            to: "MWTT",
            offset: ivec2(170, 138),
        },
    ),
    ("CPB", Between("DFKMS", "RVBT")),
    ("MPTTCB", Between("NWD", "HV")),
    ("SGSMC", Exact(ivec2(11183, 11388))),
    (
        "KFGRV",
        Relative {
            to: "QVQHWQ",
            offset: ivec2(-54, -17),
        },
    ),
    (
        "KKFKBS",
        Relative {
            to: "WT",
            offset: ivec2(203, -94),
        },
    ),
    ("FSR", Between("TQBK", "DK")),
    ("KHH", Exact(ivec2(10726, 11644))),
    ("PPNBHV", Between("WNGJR", "QVQHWQ")),
    ("QGPPJ", Exact(ivec2(10354, 10770))),
    ("VQB", Exact(ivec2(13124, 17127))),
    ("HSF", Exact(ivec2(14503, 15358))),
    ("NSMMVH", Between("VVBJ", "WHDTWM")),
    ("SHOVEL", Between("RJ", "TWQQB")),
    ("VBMM", Between("MN", "FHN")),
    (
        "QCWDRV",
        Relative {
            to: "TCGGKB",
            offset: ivec2(83, 70),
        },
    ),
    (
        "QPQFJK",
        Relative {
            to: "VWPBRK",
            offset: ivec2(-195, -274),
        },
    ),
    ("RWPSJK", Between("TJ", "HVG")),
    ("HFGJBQ", Between("SC", "MNSFK")),
    ("RHJTJ", Between("NQGTD", "VDMHHH")),
    ("TH", Exact(ivec2(9603, 11191))),
    ("QT", Between("PNVSNW", "PFQSDN")),
    (
        "PFJBGM",
        Relative {
            to: "NWNCGJ",
            offset: ivec2(-44, 52),
        },
    ),
    ("K", Exact(ivec2(10783, 12455))),
    ("CBGJCR", Between("PRWHDV", "PDBB")),
    ("WSKBQJ", Exact(ivec2(13727, 15645))),
    (
        "BDN",
        Relative {
            to: "KVTCDG",
            offset: ivec2(108, 195),
        },
    ),
    ("GK", Between("QQ", "GHQ")),
    (
        "RW",
        Relative {
            to: "RHDFVM",
            offset: ivec2(126, -164),
        },
    ),
    ("NNQWN", Between("NR", "NQJ")),
    (
        "VPN",
        Relative {
            to: "PJMWR",
            offset: ivec2(20, -238),
        },
    ),
    ("GPF", Between("DFDDP", "CJDSDH")),
    (
        "PQWCV",
        Relative {
            to: "DVWWK",
            offset: ivec2(9, 145),
        },
    ),
    (
        "BFVH",
        Relative {
            to: "RF",
            offset: ivec2(-67, 12),
        },
    ),
    ("WW", Between("MCVDB", "RKMHFV")),
    (
        "DTJC",
        Relative {
            to: "GCBTQG",
            offset: ivec2(-13, 11),
        },
    ),
    ("QJQWF", Between("BDBC", "VBQR")),
    ("VGR", Exact(ivec2(14401, 15785))),
    (
        "DBWHD",
        Relative {
            to: "FRWJH",
            offset: ivec2(33, -6),
        },
    ),
    ("WPNGS", Between("NBGV", "QVJTQW")),
    ("QRTJS", Between("DR", "JCWKJV")),
    (
        "FSVKJT",
        Relative {
            to: "GMD",
            offset: ivec2(-267, 27),
        },
    ),
    ("THN", Between("GN", "VHH")),
    (
        "NGNVNF",
        Relative {
            to: "RWNSKF",
            offset: ivec2(-109, -50),
        },
    ),
    ("JF", Between("JNJWDG", "MKQV")),
    (
        "CP",
        Relative {
            to: "DFDDP",
            offset: ivec2(-47, -18),
        },
    ),
    ("GGRJ", Between("TTWFC", "NPC")),
    (
        "GMV",
        Relative {
            to: "KHPT",
            offset: ivec2(159, 222),
        },
    ),
    ("QPRKTH", Between("QMGRNN", "GJGTKC")),
    (
        "MN",
        Relative {
            to: "DBWHD",
            offset: ivec2(-11, -35),
        },
    ),
    ("MWSNG", Between("NS", "SFKN")),
    ("JSGQ", Between("TFN", "MQWNK")),
    ("DDRP", Between("VVKRP", "TV")),
    ("NMMPNB", Between("NSMMVH", "WV")),
    ("KTC", Between("CBVMTV", "BMHJWH")),
    ("TCGGDP", Between("FPWJJR", "BHB")),
    ("FPQJ", Between("JHCB", "FRJDNJ")),
    (
        "MJFP",
        Relative {
            to: "WCBGFM",
            offset: ivec2(296, 303),
        },
    ),
    ("MR", Exact(ivec2(14822, 15523))),
    ("BFFMKF", Between("PTGF", "TTWCSK")),
    ("WRWQNC", Between("MP", "WNDRD")),
    (
        "QHKJQ",
        Relative {
            to: "RDTKST",
            offset: ivec2(15, -112),
        },
    ),
    ("NSMMVH", Between("VVBJ", "STDBD")),
    ("CNTDDC", Between("CGB", "KRCV")),
    (
        "MSBFDF",
        Relative {
            to: "PQQWMD",
            offset: ivec2(60, 174),
        },
    ),
    (
        "SNVQG",
        Relative {
            to: "RJCBB",
            offset: ivec2(-8, 33),
        },
    ),
    ("DBSNCW", Between("KVBQ", "FJD")),
    (
        "FDD",
        Relative {
            to: "KJJW",
            offset: ivec2(-41, -219),
        },
    ),
    ("DKGJTM", Exact(ivec2(14461, 16016))),
    ("BVMVTR", Between("BK", "WWCPBQ")),
    (
        "PF",
        Relative {
            to: "KKNH",
            offset: ivec2(-190, -35),
        },
    ),
    ("BKM", Between("KVTCDG", "SDRFJ")),
    ("CNSJPF", Between("FJWWK", "FPFB")),
    (
        "HN",
        Relative {
            to: "TWGW",
            offset: ivec2(-108, -4),
        },
    ),
    (
        "TWQQB",
        Relative {
            to: "QF",
            offset: ivec2(-96, -56),
        },
    ),
    ("SDND", Between("KHH", "THP")),
    ("HPQDG", Between("MJRF", "DT")),
    ("KDW", Between("QJGK", "BFHR")),
    (
        "FS",
        Relative {
            to: "NMTWV",
            offset: ivec2(13, -246),
        },
    ),
    (
        "SNDC",
        Relative {
            to: "MSV",
            offset: ivec2(43, -119),
        },
    ),
    ("STNT", Between("HDWR", "HKR")),
    ("KPBH", Exact(ivec2(14094, 15656))),
    ("FSGNRG", Exact(ivec2(14926, 16813))),
    ("KFD", Between("CGHD", "SBCG")),
    ("GQVFJ", Between("QPQFJK", "CVQV")),
    (
        "FMQGD",
        Relative {
            to: "CNWCBF",
            offset: ivec2(-123, 41),
        },
    ),
    (
        "JBBW",
        Relative {
            to: "HSNDD",
            offset: ivec2(153, 104),
        },
    ),
    ("VSTVVJ", Between("HVJSTP", "KBBMCS")),
    ("BQMKWW", Between("JCC", "NQS")),
    ("FK", Between("BHMQ", "DVWWK")),
    (
        "RWPSJK",
        Relative {
            to: "HQD",
            offset: ivec2(-249, 77),
        },
    ),
    (
        "HDM",
        Relative {
            to: "PJHQ",
            offset: ivec2(-270, -355),
        },
    ),
    (
        "HD",
        Relative {
            to: "VWMJ",
            offset: ivec2(-100, -37),
        },
    ),
    ("CNSJPF", Between("FPFB", "BDBC")),
    (
        "CRDD",
        Relative {
            to: "WHG",
            offset: ivec2(124, -272),
        },
    ),
    (
        "BST",
        Relative {
            to: "QV",
            offset: ivec2(-20, 238),
        },
    ),
    (
        "RQ",
        Relative {
            to: "CF",
            offset: ivec2(-77, 122),
        },
    ),
    ("THT", Between("NTK", "BDN")),
    (
        "BW",
        Relative {
            to: "FSVKJT",
            offset: ivec2(44, 198),
        },
    ),
    ("RWNSKF", Exact(ivec2(14646, 15571))),
    (
        "JKQRCW",
        Relative {
            to: "WGPGJT",
            offset: ivec2(-83, 102),
        },
    ),
    ("KDSJJS", Between("RSV", "TSK")),
    ("CKBRGP", Between("VSQM", "MQWBQS")),
    (
        "KB",
        Relative {
            to: "TPQHPK",
            offset: ivec2(-92, -93),
        },
    ),
    (
        "NPR",
        Relative {
            to: "WJDGNG",
            offset: ivec2(-159, -222),
        },
    ),
    ("BGFB", Between("HPPKKG", "KFGRV")),
    (
        "HV",
        Relative {
            to: "BG",
            offset: ivec2(-153, -478),
        },
    ),
    ("WN", Between("HPQDG", "QJRGV")),
    (
        "WWP",
        Relative {
            to: "JNPHRC",
            offset: ivec2(-229, -150),
        },
    ),
    (
        "QB",
        Relative {
            to: "DDFK",
            offset: ivec2(-230, 143),
        },
    ),
    ("RMN", Between("TDBNCP", "BNJPFG")),
    (
        "MQN",
        Relative {
            to: "KJJW",
            offset: ivec2(-41, -219),
        },
    ),
    ("QCFS", Between("MSKPFF", "GTKBH")),
    ("DTQFF", Exact(ivec2(10357, 11286))),
    (
        "JWB",
        Relative {
            to: "KD",
            offset: ivec2(192, -145),
        },
    ),
    (
        "TGGJ",
        Relative {
            to: "NHM",
            offset: ivec2(-320, -282),
        },
    ),
    (
        "DNDT",
        Relative {
            to: "FM",
            offset: ivec2(-210, -149),
        },
    ),
    ("RJHPSV", Between("PRVGSR", "JPD")),
    (
        "RJHPSV",
        Relative {
            to: "VQHSSN",
            offset: ivec2(-111, -94),
        },
    ),
    (
        "KQKJW",
        Relative {
            to: "MSVHTF",
            offset: ivec2(246, -140),
        },
    ),
    (
        "WKRKS",
        Relative {
            to: "QKC",
            offset: ivec2(-302, 19),
        },
    ),
    (
        "HPNT",
        Relative {
            to: "SDPS",
            offset: ivec2(66, -33),
        },
    ),
    (
        "KQKJW",
        Relative {
            to: "FS",
            offset: ivec2(246, -140),
        },
    ),
    ("KK", Between("PMM", "QSGW")),
    (
        "FRC",
        Relative {
            to: "JPPRG",
            offset: ivec2(-61, 81),
        },
    ),
    (
        "KQF",
        Relative {
            to: "BVPT",
            offset: ivec2(-17, 57),
        },
    ),
    (
        "MVF",
        Relative {
            to: "FNV",
            offset: ivec2(56, 33),
        },
    ),
    ("HBFBMF", Exact(ivec2(15166, 15409))),
    ("FMQV", Between("RP", "D")),
    (
        "MQNN",
        Relative {
            to: "QJRGV",
            offset: ivec2(216, 28),
        },
    ),
    ("GJNVK", Between("NFQQ", "PW")),
    ("BMHM", Between("BJKM", "FGRKQ")),
    ("VQQKF", Exact(ivec2(14357, 14615))),
    ("JFMWP", Between("QCFS", "GTR")),
    (
        "BFV",
        Relative {
            to: "CM",
            offset: ivec2(239, -249),
        },
    ),
    ("STNT", Between("WM", "SFBNQP")),
    (
        "CG",
        Relative {
            to: "HSF",
            offset: ivec2(124, -278),
        },
    ),
    ("NPV", Exact(ivec2(15274, 16478))),
    (
        "QKJB",
        Relative {
            to: "BRF",
            offset: ivec2(-96, 79),
        },
    ),
    (
        "MTC",
        Relative {
            to: "JG",
            offset: ivec2(-167, 406),
        },
    ),
    ("PQDRV", Between("RJQG", "RSSJ")),
    (
        "QSGW",
        Relative {
            to: "WGCHVP",
            offset: ivec2(70, 62),
        },
    ),
    (
        "THT",
        Relative {
            to: "TKSG",
            offset: ivec2(-207, -25),
        },
    ),
    (
        "BFV",
        Relative {
            to: "CKDRQ",
            offset: ivec2(239, -249),
        },
    ),
    (
        "JM",
        Relative {
            to: "TG",
            offset: ivec2(-282, -60),
        },
    ),
    ("PCCDQ", Between("GPNDNJ", "GCNJVH")),
    ("F", Between("HVG", "TJ")),
    ("BGDHHQ", Between("SHQS", "VVS")),
    ("KK", Between("BGKJ", "WRQGJ")),
    ("WV", Between("BHTDPG", "VSTVVJ")),
    ("DCTK", Between("DQR", "DT")),
    (
        "RVBT",
        Relative {
            to: "JWNBR",
            offset: ivec2(-31, 93),
        },
    ),
    (
        "KVJPF",
        Relative {
            to: "QSRH",
            offset: ivec2(-184, 433),
        },
    ),
    ("MP", Between("WHG", "JPGWQC")),
    ("FRNBR", Exact(ivec2(10507, 11052))),
    ("WBVV", Between("QQJF", "RM")),
    (
        "TKHVMM",
        Relative {
            to: "JRHGKK",
            offset: ivec2(-272, -116),
        },
    ),
    (
        "QSJQC",
        Relative {
            to: "S",
            offset: ivec2(156, -238),
        },
    ),
    ("FCP", Between("CRDD", "GKJSVR")),
    ("GPF", Between("CJDSDH", "TVNW")),
    (
        "DBSNCW",
        Relative {
            to: "SNBNK",
            offset: ivec2(-353, 177),
        },
    ),
    ("DMRRSS", Between("GQN", "HGHTCJ")),
    (
        "RSH",
        Relative {
            to: "FSHMF",
            offset: ivec2(-104, 186),
        },
    ),
    (
        "KBBD",
        Relative {
            to: "FQRC",
            offset: ivec2(-45, 122),
        },
    ),
    ("HM", Between("BPFD", "WDBSP")),
    ("FSQ", Between("RHDSW", "MHNMHV")),
    ("HNKC", Between("JGSNN", "TBCTF")),
    (
        "HFGJBQ",
        Relative {
            to: "JMC",
            offset: ivec2(-78, -328),
        },
    ),
    (
        "MFRQ",
        Relative {
            to: "TTRB",
            offset: ivec2(-73, -192),
        },
    ),
    ("BBMSN", Between("TCGGKB", "JGMDSC")),
    ("THK", Exact(ivec2(14898, 15757))),
    ("PSMVMN", Between("RWRKG", "GHNKS")),
    ("WP", Between("NCBM", "JWHSFJ")),
    (
        "MHNMHV",
        Relative {
            to: "PH",
            offset: ivec2(213, -154),
        },
    ),
    (
        "WFWQV",
        Relative {
            to: "BFWF",
            offset: ivec2(-223, 252),
        },
    ),
    (
        "NQGTD",
        Relative {
            to: "QSJQC",
            offset: ivec2(-45, 15),
        },
    ),
    ("GQT", Between("TPTG", "MQNN")),
    ("RT", Between("HDM", "JBBW")),
    ("QHKJQ", Between("ND", "HPBV")),
    (
        "NFVNK",
        Relative {
            to: "RTRM",
            offset: ivec2(26, -81),
        },
    ),
    ("GPNDNJ", Exact(ivec2(11103, 11801))),
    ("MSDSHQ", Exact(ivec2(11010, 11140))),
    ("NFVNK", Between("FDMF", "SW")),
    (
        "PF",
        Relative {
            to: "FN",
            offset: ivec2(125, 200),
        },
    ),
    (
        "HWS",
        Relative {
            to: "VWMJ",
            offset: ivec2(-100, -37),
        },
    ),
    ("THP", Exact(ivec2(10242, 11558))),
    (
        "WBPTV",
        Relative {
            to: "KDG",
            offset: ivec2(-13, -66),
        },
    ),
    (
        "VJ",
        Relative {
            to: "NW",
            offset: ivec2(-263, 239),
        },
    ),
    ("GQVFJ", Between("JRNSJ", "WGCHVP")),
    (
        "GJHP",
        Relative {
            to: "NHHJ",
            offset: ivec2(-296, -107),
        },
    ),
    (
        "MVF",
        Relative {
            to: "BPFD",
            offset: ivec2(56, 33),
        },
    ),
    (
        "RMRM",
        Relative {
            to: "DDMGF",
            offset: ivec2(229, 288),
        },
    ),
    ("JWCGS", Exact(ivec2(14269, 15910))),
    ("STDBD", Between("BHGW", "GRJ")),
    (
        "THF",
        Relative {
            to: "DFB",
            offset: ivec2(125, 381),
        },
    ),
    (
        "CPKGR",
        Relative {
            to: "WPVD",
            offset: ivec2(38, -200),
        },
    ),
    ("SJPH", Between("NC", "WGCNDH")),
    (
        "PWGGF",
        Relative {
            to: "HSF",
            offset: ivec2(298, 30),
        },
    ),
    ("HP", Between("FHDKV", "FWHRN")),
    ("JTNJPW", Between("CBVMTV", "BMHJWH")),
    (
        "NWSGJ",
        Relative {
            to: "RN",
            offset: ivec2(-78, 184),
        },
    ),
    (
        "TW",
        Relative {
            to: "WMJV",
            offset: ivec2(-38, 92),
        },
    ),
    (
        "JMK",
        Relative {
            to: "WMNK",
            offset: ivec2(67, 113),
        },
    ),
    ("JGSNN", Between("NMBW", "CSDB")),
    ("HB", Exact(ivec2(10776, 11998))),
    ("NPV", Between("BVPT", "HDTMHS")),
    ("GGRJ", Between("TWFQK", "FBJ")),
    ("WD", Between("RKDNFH", "DFBFWH")),
    ("BDQJH", Between("MHFW", "DBFQ")),
    (
        "QMDM",
        Relative {
            to: "TPQHPK",
            offset: ivec2(184, -38),
        },
    ),
    ("CGV", Between("NG", "W")),
    (
        "WJWKV",
        Relative {
            to: "BDG",
            offset: ivec2(76, -67),
        },
    ),
    (
        "M",
        Relative {
            to: "QCQ",
            offset: ivec2(-28, -199),
        },
    ),
    ("THWMF", Exact(ivec2(10296, 11747))),
    ("KKFKBS", Between("PPMM", "SNVQG")),
    (
        "FFFBD",
        Relative {
            to: "J",
            offset: ivec2(-87, 88),
        },
    ),
    (
        "HDF",
        Relative {
            to: "HHGWG",
            offset: ivec2(331, -3),
        },
    ),
    ("SMMHQ", Between("RMQJVS", "TSF")),
    ("CJDSDH", Between("DC", "BPGNQ")),
    ("DMHF", Between("RHW", "DRM")),
    ("PDBPQ", Between("VJVF", "B")),
    (
        "KVJPF",
        Relative {
            to: "HVSS",
            offset: ivec2(-184, 433),
        },
    ),
    ("DMS", Exact(ivec2(9891, 10691))),
    (
        "HMVMM",
        Relative {
            to: "PWFMMV",
            offset: ivec2(-131, -327),
        },
    ),
    ("MWHPN", Between("QCV", "VTP")),
    ("MCHVP", Exact(ivec2(14363, 15198))),
    (
        "RMTWC",
        Relative {
            to: "VF",
            offset: ivec2(13, 71),
        },
    ),
    (
        "JWB",
        Relative {
            to: "DQCM",
            offset: ivec2(192, -145),
        },
    ),
    (
        "DQR",
        Relative {
            to: "SFBNQP",
            offset: ivec2(-373, -93),
        },
    ),
    ("RBPVC", Between("SPTVJV", "SFMS")),
    ("SW", Exact(ivec2(14053, 16018))),
    ("TNK", Between("ND", "JPD")),
    ("TQDHD", Between("NGG", "FKWMC")),
    ("NDBMJG", Exact(ivec2(13677, 16297))),
    ("TFFJWM", Between("FRHD", "NP")),
    (
        "BVSS",
        Relative {
            to: "VCC",
            offset: ivec2(-126, -308),
        },
    ),
    (
        "HJQBTH",
        Relative {
            to: "HWS",
            offset: ivec2(47, -97),
        },
    ),
    ("WV", Between("FGWN", "BHTDPG")),
    ("MQN", Between("KPBH", "PCB")),
    (
        "WJWKV",
        Relative {
            to: "VWGBKG",
            offset: ivec2(-211, 155),
        },
    ),
    ("Q", Between("WBGBV", "G")),
    ("PDNVM", Exact(ivec2(14349, 16070))),
    ("DQG", Exact(ivec2(11012, 11855))),
    ("NNRHH", Between("RMN", "PNFPFS")),
    ("HR", Between("NPJ", "WFSJN")),
    ("PNMF", Between("HHDGS", "QFJS")),
    (
        "WJWKV",
        Relative {
            to: "WSFGSN",
            offset: ivec2(76, -67),
        },
    ),
    ("PTC", Exact(ivec2(14691, 16279))),
    (
        "NCQBQK",
        Relative {
            to: "GVKBPB",
            offset: ivec2(17, 293),
        },
    ),
    (
        "VWQDH",
        Relative {
            to: "RHDFVM",
            offset: ivec2(126, -164),
        },
    ),
    (
        "JMFT",
        Relative {
            to: "VSKJF",
            offset: ivec2(250, -198),
        },
    ),
    ("GPGK", Exact(ivec2(14307, 15068))),
    ("DKQTF", Between("SCTDR", "JMNGHQ")),
    (
        "W",
        Relative {
            to: "VQ",
            offset: ivec2(74, -149),
        },
    ),
    (
        "SC",
        Relative {
            to: "TMFW",
            offset: ivec2(-67, 286),
        },
    ),
    ("BKM", Exact(ivec2(14041, 14557))),
    (
        "WKRKS",
        Relative {
            to: "FRJDNJ",
            offset: ivec2(19, -68),
        },
    ),
    ("FP", Exact(ivec2(11078, 12270))),
    ("MWTT", Between("SN", "SPT")),
    ("HWBR", Exact(ivec2(10424, 10930))),
    ("FGWN", Between("NTRMFC", "HBFBMF")),
    ("PC", Between("ST", "DQW")),
    ("BWRJB", Exact(ivec2(13653, 15010))),
    ("DKJBMJ", Between("DKGJTM", "TRTT")),
    (
        "NB",
        Relative {
            to: "DDDM",
            offset: ivec2(-57, 166),
        },
    ),
    (
        "NFSMS",
        Relative {
            to: "HHGWG",
            offset: ivec2(331, -3),
        },
    ),
    (
        "VMRGTG",
        Relative {
            to: "HGD",
            offset: ivec2(-331, -143),
        },
    ),
    ("NW", Exact(ivec2(10765, 11578))),
    ("GVRD", Between("HGD", "VS")),
    ("WSFGSN", Exact(ivec2(14787, 15479))),
    ("KGMSBK", Exact(ivec2(10151, 10949))),
    (
        "BTJCSR",
        Relative {
            to: "MDWQVN",
            offset: ivec2(175, -204),
        },
    ),
    ("JPK", Between("QMCV", "MHCSS")),
    ("CGHD", Between("GC", "JNNVKG")),
    (
        "QPW",
        Relative {
            to: "BGSMPV",
            offset: ivec2(7, -131),
        },
    ),
    ("GMD", Between("FDD", "QSRH")),
    ("HKBTHS", Between("FTWN", "DDFK")),
    (
        "WB",
        Relative {
            to: "DDDM",
            offset: ivec2(86, -142),
        },
    ),
    ("RJQG", Between("VV", "CGVT")),
    ("FQRC", Between("CJGVVT", "MBQ")),
    (
        "CKQPNV",
        Relative {
            to: "BSF",
            offset: ivec2(-236, 373),
        },
    ),
    (
        "FSWDW",
        Relative {
            to: "RPR",
            offset: ivec2(-57, -129),
        },
    ),
    ("SDQSQ", Between("PKP", "SQWK")),
    (
        "KNK",
        Relative {
            to: "JMNGHQ",
            offset: ivec2(-289, -164),
        },
    ),
    ("MJNW", Exact(ivec2(10671, 11485))),
    ("TQDHD", Between("KQF", "SJJMJ")),
    (
        "MWS",
        Relative {
            to: "KMM",
            offset: ivec2(-185, -75),
        },
    ),
    ("QQGPGF", Between("RHJTJ", "DQG")),
    ("VQQKF", Between("CKBT", "PN")),
    (
        "STNT",
        Relative {
            to: "RJCBB",
            offset: ivec2(-8, 33),
        },
    ),
    (
        "QPW",
        Relative {
            to: "NVS",
            offset: ivec2(7, -131),
        },
    ),
    ("FMQGD", Between("DV", "DPFP")),
    ("WW", Between("JHD", "SCRFM")),
    (
        "RRWMTR",
        Relative {
            to: "SDND",
            offset: ivec2(-127, -21),
        },
    ),
    (
        "RKMHFV",
        Relative {
            to: "MSKPFF",
            offset: ivec2(-4, -13),
        },
    ),
    (
        "VVJ",
        Relative {
            to: "PH",
            offset: ivec2(174, 39),
        },
    ),
    (
        "PNMF",
        Relative {
            to: "MWB",
            offset: ivec2(-117, 189),
        },
    ),
    (
        "BWKQ",
        Relative {
            to: "CBVMTV",
            offset: ivec2(-10, -74),
        },
    ),
    ("VWQDH", Exact(ivec2(14324, 15663))),
    (
        "SCTDR",
        Relative {
            to: "DVMDDD",
            offset: ivec2(289, 164),
        },
    ),
    ("VM", Between("TDQFGW", "VMM")),
    ("HVHW", Between("JSFDB", "RHF")),
    ("GCMQSC", Between("BDTT", "BGSMPV")),
    ("CP", Exact(ivec2(13459, 14940))),
    ("WC", Between("VVS", "SHQS")),
    ("DFKMS", Between("GJMTQB", "QQFTP")),
    ("FDMF", Between("RTDS", "CGCRWN")),
    (
        "FVPNCT",
        Relative {
            to: "FNB",
            offset: ivec2(-223, 153),
        },
    ),
    (
        "GRJ",
        Relative {
            to: "RMQJVS",
            offset: ivec2(-171, 144),
        },
    ),
    ("CJMM", Between("MTC", "PQF")),
    (
        "DFBFWH",
        Relative {
            to: "RQ",
            offset: ivec2(-161, -217),
        },
    ),
    ("WHDTWM", Between("HHDGS", "QFJS")),
    ("WRWQNC", Between("MWNF", "KQ")),
    ("MHHWBG", Between("RPR", "CPGDG")),
    ("SDPR", Between("MHCSS", "QMCV")),
    (
        "JBM",
        Relative {
            to: "BVWC",
            offset: ivec2(-242, 16),
        },
    ),
    ("SMMHQ", Exact(ivec2(14381, 16580))),
    ("QF", Between("CGV", "CR")),
    (
        "HCGP",
        Relative {
            to: "VSQVB",
            offset: ivec2(-180, 148),
        },
    ),
    ("WDBM", Between("KVBQ", "TFSQ")),
    ("NRF", Between("MTKG", "QHFKK")),
    ("RQRFN", Between("RTDS", "JKMJ")),
    (
        "RW",
        Relative {
            to: "HNBRH",
            offset: ivec2(-99, -103),
        },
    ),
    (
        "DPQJM",
        Relative {
            to: "TBMB",
            offset: ivec2(-40, 169),
        },
    ),
    (
        "RVPQK",
        Relative {
            to: "HHQ",
            offset: ivec2(-149, 39),
        },
    ),
    (
        "PWGGF",
        Relative {
            to: "WRWN",
            offset: ivec2(298, 30),
        },
    ),
    (
        "MDWQVN",
        Relative {
            to: "PDNVM",
            offset: ivec2(61, 117),
        },
    ),
    ("PNFPFS", Exact(ivec2(14696, 15915))),
    ("PSKMF", Between("JS", "WRD")),
    (
        "JMWF",
        Relative {
            to: "QPVN",
            offset: ivec2(190, -256),
        },
    ),
    ("DFRCG", Exact(ivec2(13932, 16114))),
    ("FFT", Between("GVRD", "QVWJHD")),
    (
        "FPWJJR",
        Relative {
            to: "DPJ",
            offset: ivec2(209, -97),
        },
    ),
    ("CHRJV", Exact(ivec2(10729, 11684))),
    (
        "SR",
        Relative {
            to: "ND",
            offset: ivec2(-50, 230),
        },
    ),
    (
        "VCFRB",
        Relative {
            to: "GVD",
            offset: ivec2(-99, 59),
        },
    ),
    ("JPPRG", Between("BSNQPR", "JMWF")),
    ("CSMWFT", Between("FRBN", "RCT")),
    (
        "PVRQJH",
        Relative {
            to: "VGRNKJ",
            offset: ivec2(247, -157),
        },
    ),
    (
        "FM",
        Relative {
            to: "MHQRGK",
            offset: ivec2(-178, 86),
        },
    ),
    (
        "CQN",
        Relative {
            to: "JP",
            offset: ivec2(17, 6),
        },
    ),
    (
        "QKJB",
        Relative {
            to: "BWRJB",
            offset: ivec2(-96, 79),
        },
    ),
    ("NRF", Exact(ivec2(14171, 15181))),
    (
        "DDSGSW",
        Relative {
            to: "HDBNP",
            offset: ivec2(-49, -164),
        },
    ),
    ("WPCWW", Between("TSSG", "NN")),
    (
        "TQF",
        Relative {
            to: "VM",
            offset: ivec2(-85, 24),
        },
    ),
    (
        "TM",
        Relative {
            to: "MK",
            offset: ivec2(-31, 14),
        },
    ),
    (
        "TDMS",
        Relative {
            to: "PT",
            offset: ivec2(123, 140),
        },
    ),
    ("HP", Exact(ivec2(13734, 16736))),
    ("FWM", Between("RFJP", "RGVHD")),
    ("BMSDWG", Between("DTQFF", "BR")),
    ("NWNCGJ", Between("GS", "NVRHT")),
    ("WQC", Between("PPNBHV", "GQT")),
    ("CWFMB", Between("GBKHH", "FMQV")),
    ("GSD", Between("FNB", "MW")),
    (
        "PWFMMV",
        Relative {
            to: "NFSMS",
            offset: ivec2(136, 65),
        },
    ),
    (
        "VGRNKJ",
        Relative {
            to: "VQB",
            offset: ivec2(236, 30),
        },
    ),
    ("GCBTQG", Between("RV", "JMK")),
    ("VKT", Exact(ivec2(10649, 11266))),
    (
        "TRB",
        Relative {
            to: "SDPS",
            offset: ivec2(66, -33),
        },
    ),
    (
        "QK",
        Relative {
            to: "HWBR",
            offset: ivec2(-128, 241),
        },
    ),
    (
        "VHH",
        Relative {
            to: "KCHWTK",
            offset: ivec2(63, 162),
        },
    ),
    ("WBGBV", Exact(ivec2(10687, 11619))),
    (
        "FHN",
        Relative {
            to: "N",
            offset: ivec2(23, 57),
        },
    ),
    ("SSV", Between("BSJVPR", "HPPKKG")),
    ("KSPMB", Exact(ivec2(11419, 12206))),
    (
        "VWQDH",
        Relative {
            to: "BKVGQ",
            offset: ivec2(312, -350),
        },
    ),
    ("MFJCW", Between("GDT", "QVJTQW")),
    ("MNSVQV", Exact(ivec2(15327, 16933))),
    ("QCV", Exact(ivec2(14299, 16195))),
    ("SPT", Between("TKHVMM", "MNTRKM")),
    (
        "GH",
        Relative {
            to: "RSPPJ",
            offset: ivec2(87, -115),
        },
    ),
    (
        "QCQ",
        Relative {
            to: "NCRD",
            offset: ivec2(-76, -7),
        },
    ),
    ("SB", Between("HMVMM", "FBMBQH")),
    (
        "JHCB",
        Relative {
            to: "BJ",
            offset: ivec2(137, 46),
        },
    ),
    ("KV", Between("BSSD", "HMSJVP")),
    (
        "SH",
        Relative {
            to: "SKMNM",
            offset: ivec2(-76, -56),
        },
    ),
    ("HRSB", Between("PBHQS", "MJ")),
    ("KTMRM", Between("BWM", "FSNFHC")),
    ("HVHW", Between("TNN", "JSFDB")),
    ("HHW", Between("FGFJV", "JVF")),
    (
        "TDDQN",
        Relative {
            to: "FD",
            offset: ivec2(-80, -2),
        },
    ),
    (
        "RVP",
        Relative {
            to: "HBKRJ",
            offset: ivec2(-8, -58),
        },
    ),
    (
        "PPDRT",
        Relative {
            to: "HR",
            offset: ivec2(436, 254),
        },
    ),
    (
        "SDRFJ",
        Relative {
            to: "NTK",
            offset: ivec2(-108, -195),
        },
    ),
    (
        "JGMDSC",
        Relative {
            to: "MWFWW",
            offset: ivec2(-83, -70),
        },
    ),
    (
        "FRWJH",
        Relative {
            to: "JSD",
            offset: ivec2(-132, -2),
        },
    ),
    ("DF", Between("QMHBK", "BJFNVT")),
    ("PSKMF", Between("JS", "WWP")),
    ("G", Exact(ivec2(10489, 11391))),
    ("CKQPNV", Exact(ivec2(14541, 16799))),
    ("RM", Between("VPN", "QV")),
    (
        "WGPGJT",
        Relative {
            to: "RNN",
            offset: ivec2(-110, -310),
        },
    ),
    ("WNNHP", Between("WKM", "VRDMFB")),
    ("PTMBDT", Between("NGT", "CSP")),
    ("RMTWC", Between("KGBPH", "PFHJD")),
    (
        "KD",
        Relative {
            to: "GNHS",
            offset: ivec2(340, -23),
        },
    ),
    (
        "NVJQSM",
        Relative {
            to: "MSV",
            offset: ivec2(43, -119),
        },
    ),
    (
        "JWHSFJ",
        Relative {
            to: "SGSMC",
            offset: ivec2(-259, -108),
        },
    ),
    (
        "DNDT",
        Relative {
            to: "TRCW",
            offset: ivec2(-262, 76),
        },
    ),
    (
        "MQKFBH",
        Relative {
            to: "QSRH",
            offset: ivec2(-160, 356),
        },
    ),
    (
        "CSP",
        Relative {
            to: "JMC",
            offset: ivec2(-78, -328),
        },
    ),
    (
        "FVPNCT",
        Relative {
            to: "STDB",
            offset: ivec2(-47, -129),
        },
    ),
    (
        "QJRGV",
        Relative {
            to: "RJF",
            offset: ivec2(53, -127),
        },
    ),
    (
        "TBMB",
        Relative {
            to: "QDVB",
            offset: ivec2(10, 269),
        },
    ),
    (
        "QCFS",
        Relative {
            to: "DFTBF",
            offset: ivec2(-179, -76),
        },
    ),
    (
        "RD",
        Relative {
            to: "CF",
            offset: ivec2(-77, 122),
        },
    ),
    ("JFMWP", Between("RBPVC", "GTR")),
    ("JPD", Between("VDGJGV", "HJW")),
    ("WD", Between("RKDNFH", "TNN")),
    ("JB", Between("CJMM", "CPB")),
    ("PMMNFR", Between("CJ", "MSBFDF")),
    ("QDVB", Between("JW", "V")),
    (
        "VQ",
        Relative {
            to: "HFK",
            offset: ivec2(102, -133),
        },
    ),
    ("MQFQRS", Between("PPNBHV", "RFH")),
    (
        "NCBM",
        Relative {
            to: "SJPH",
            offset: ivec2(-228, -183),
        },
    ),
    ("GS", Exact(ivec2(11012, 11117))),
    ("TWFQK", Exact(ivec2(14865, 15447))),
    ("TDQFGW", Between("HS", "DTV")),
    (
        "TFFJWM",
        Relative {
            to: "FSWK",
            offset: ivec2(149, -91),
        },
    ),
    (
        "JPGWQC",
        Relative {
            to: "GKJSVR",
            offset: ivec2(-124, 272),
        },
    ),
    ("HMP", Between("DMS", "KGMSBK")),
    (
        "SWD",
        Relative {
            to: "F",
            offset: ivec2(-46, -6),
        },
    ),
    (
        "BGDHHQ",
        Relative {
            to: "GQSQ",
            offset: ivec2(-66, 44),
        },
    ),
    ("QJQWF", Exact(ivec2(13781, 15537))),
    (
        "JPPP",
        Relative {
            to: "CJ",
            offset: ivec2(-60, -174),
        },
    ),
    ("NHFQ", Between("GM", "PBGCMH")),
    ("WDBM", Between("TFSQ", "FC")),
    ("T", Between("QDTTWS", "FNV")),
    ("MFRQ", Between("FRBN", "RCT")),
    (
        "FTDWCS",
        Relative {
            to: "WP",
            offset: ivec2(50, -74),
        },
    ),
    ("NVRHT", Between("NFNMB", "DVPKDJ")),
    ("SDQSQ", Between("PSMVMN", "CSP")),
    (
        "FSGNRG",
        Relative {
            to: "BJ",
            offset: ivec2(137, 46),
        },
    ),
    ("BPMQP", Between("JBB", "HRMWC")),
    ("BR", Exact(ivec2(10859, 11010))),
    ("SSMV", Between("MJFP", "GWQ")),
    ("MSVHTF", Between("VVQFQ", "JKFDT")),
    (
        "DPKK",
        Relative {
            to: "JBKMMV",
            offset: ivec2(73, -278),
        },
    ),
    ("JRHGKK", Between("MSDSHQ", "BMSDWG")),
    (
        "GBKHH",
        Relative {
            to: "RFJGNR",
            offset: ivec2(-66, 16),
        },
    ),
    ("BKHSK", Between("RFG", "NFW")),
    (
        "THK",
        Relative {
            to: "SCRFM",
            offset: ivec2(110, 14),
        },
    ),
    ("HN", Exact(ivec2(14843, 15589))),
    (
        "BGFB",
        Relative {
            to: "PGPW",
            offset: ivec2(-79, 159),
        },
    ),
    ("DS", Between("QPVN", "CFSVR")),
    ("JFGHM", Between("KCHWTK", "RTPTM")),
    (
        "GH",
        Relative {
            to: "TQTSM",
            offset: ivec2(87, -115),
        },
    ),
    (
        "RMGFTV",
        Relative {
            to: "MPTTCB",
            offset: ivec2(-286, 94),
        },
    ),
    ("VMM", Between("PW", "NFQQ")),
    ("JSGQ", Between("PDBPQ", "TFN")),
    ("X", Between("TW", "VJVF")),
    ("WNDRD", Exact(ivec2(14082, 14795))),
    ("QQFTP", Exact(ivec2(10998, 10483))),
    ("HPNT", Between("NP", "FRHD")),
    (
        "PNKJWT",
        Relative {
            to: "CPGDG",
            offset: ivec2(-166, -215),
        },
    ),
    (
        "HMSJVP",
        Relative {
            to: "PJDKQ",
            offset: ivec2(339, 75),
        },
    ),
    ("KTC", Between("HRMWC", "JBB")),
    ("NR", Exact(ivec2(10643, 11644))),
    (
        "DVPKDJ",
        Relative {
            to: "WWKHKD",
            offset: ivec2(-115, -97),
        },
    ),
    ("QJKRCR", Exact(ivec2(10125, 11452))),
    ("S", Exact(ivec2(10754, 12232))),
    ("NVJQSM", Between("QMHBK", "BJFNVT")),
    ("MT", Between("QWS", "DFRCG")),
    (
        "TP",
        Relative {
            to: "MNSFK",
            offset: ivec2(67, -286),
        },
    ),
    ("WJ", Between("HT", "TG")),
    ("PRVGSR", Between("QKRQNP", "NWSGJ")),
    (
        "SB",
        Relative {
            to: "WMJV",
            offset: ivec2(-38, 92),
        },
    ),
    (
        "FQKC",
        Relative {
            to: "WKFP",
            offset: ivec2(-163, 177),
        },
    ),
    (
        "JW",
        Relative {
            to: "HMP",
            offset: ivec2(137, 206),
        },
    ),
    ("MNTRKM", Between("H", "Q")),
    (
        "CR",
        Relative {
            to: "TN",
            offset: ivec2(-115, 220),
        },
    ),
    ("RFJGNR", Between("SH", "VJ")),
    ("QRTJS", Between("DR", "VM")),
    ("JMMQVD", Between("J", "VCC")),
    ("TDDQN", Exact(ivec2(14052, 16091))),
    ("GHQ", Between("GHNKS", "RWRKG")),
    (
        "WRD",
        Relative {
            to: "PT",
            offset: ivec2(-142, 6),
        },
    ),
    ("RV", Between("P", "RTJHBQ")),
    (
        "NFBTKR",
        Relative {
            to: "FPQJ",
            offset: ivec2(136, -253),
        },
    ),
    (
        "CKQPNV",
        Relative {
            to: "QKC",
            offset: ivec2(-302, 19),
        },
    ),
    (
        "DDSGSW",
        Relative {
            to: "RMSKCV",
            offset: ivec2(-49, -164),
        },
    ),
    ("GPV", Between("JPPP", "PQQWMD")),
    (
        "RMGFTV",
        Relative {
            to: "GKS",
            offset: ivec2(-286, 94),
        },
    ),
    (
        "BJKM",
        Relative {
            to: "PPVDS",
            offset: ivec2(432, -102),
        },
    ),
    (
        "GV",
        Relative {
            to: "RGKRS",
            offset: ivec2(-250, 198),
        },
    ),
    ("NS", Between("HSN", "CGN")),
    ("CN", Between("JR", "RMMCK")),
    ("SN", Between("CSTST", "PSCBS")),
    (
        "DKJBMJ",
        Relative {
            to: "FSWK",
            offset: ivec2(149, -91),
        },
    ),
    (
        "MFJCW",
        Relative {
            to: "JGGQKC",
            offset: ivec2(384, 83),
        },
    ),
    ("TTRB", Between("HJ", "DBM")),
    (
        "GQVFJ",
        Relative {
            to: "RGDWG",
            offset: ivec2(-182, -151),
        },
    ),
    (
        "WC",
        Relative {
            to: "PTMBDT",
            offset: ivec2(201, 40),
        },
    ),
    (
        "SCRFM",
        Relative {
            to: "NBGV",
            offset: ivec2(77, -34),
        },
    ),
    (
        "C",
        Relative {
            to: "KSPMB",
            offset: ivec2(-303, -48),
        },
    ),
    ("HM", Between("WDBSP", "RMSKCV")),
    ("QT", Between("CGCRWN", "RTDS")),
    (
        "WBVV",
        Relative {
            to: "SPCQV",
            offset: ivec2(107, -22),
        },
    ),
    ("GJ", Between("BMHM", "CFVDG")),
    ("MHHWBG", Exact(ivec2(13216, 17226))),
    ("GNHS", Between("MHFW", "DBFQ")),
    (
        "BNJPFG",
        Relative {
            to: "MHNWFD",
            offset: ivec2(103, 154),
        },
    ),
    ("GCNJVH", Exact(ivec2(11193, 11777))),
    (
        "NQJ",
        Relative {
            to: "MFSGR",
            offset: ivec2(-231, -162),
        },
    ),
    ("MK", Exact(ivec2(10189, 11902))),
    (
        "WN",
        Relative {
            to: "BD",
            offset: ivec2(22, -42),
        },
    ),
    (
        "RBRPSK",
        Relative {
            to: "DPKK",
            offset: ivec2(-145, 283),
        },
    ),
    ("GJ", Between("CFVDG", "WKVSMF")),
    ("PCB", Between("WQC", "MT")),
    (
        "MQWBQS",
        Relative {
            to: "MTKG",
            offset: ivec2(204, -204),
        },
    ),
    ("QPRKTH", Exact(ivec2(14421, 16422))),
    (
        "VTKFP",
        Relative {
            to: "PFN",
            offset: ivec2(145, -89),
        },
    ),
    ("TCGGDP", Between("KGBPH", "PFHJD")),
    ("CSMDV", Between("JR", "RMMCK")),
    ("MQV", Between("MCQRRN", "KWBTV")),
    ("TB", Exact(ivec2(14370, 17056))),
    ("CNTDDC", Between("CVW", "TNCD")),
    ("MFJCW", Between("NGNVNF", "GDT")),
    ("MQV", Between("PBHQS", "MJ")),
    ("NFNMB", Exact(ivec2(10714, 11256))),
    (
        "PMMNFR",
        Relative {
            to: "WDDCNN",
            offset: ivec2(-52, -69),
        },
    ),
    ("MFSGR", Exact(ivec2(11050, 11478))),
    ("NTHQFS", Exact(ivec2(15014, 16193))),
    (
        "HDTMHS",
        Relative {
            to: "SJJMJ",
            offset: ivec2(17, -57),
        },
    ),
    ("MBQ", Between("DRPSP", "HG")),
    (
        "PQWCV",
        Relative {
            to: "GSD",
            offset: ivec2(9, 145),
        },
    ),
    (
        "BJKM",
        Relative {
            to: "WDDCNN",
            offset: ivec2(432, -102),
        },
    ),
    (
        "JVV",
        Relative {
            to: "VTDKM",
            offset: ivec2(-126, 149),
        },
    ),
    ("FFT", Between("QVWJHD", "WNBNSC")),
    ("WJH", Between("BPGNQ", "SR")),
    ("RBRPSK", Between("DPFP", "DV")),
    ("SK", Between("PBGCMH", "GM")),
    ("FC", Exact(ivec2(13717, 16410))),
    (
        "BK",
        Relative {
            to: "DDMGF",
            offset: ivec2(229, 288),
        },
    ),
    ("BQMKWW", Exact(ivec2(14267, 15710))),
    ("WMNK", Between("HNKC", "MJNW")),
    (
        "WR",
        Relative {
            to: "TDBNCP",
            offset: ivec2(-103, -154),
        },
    ),
    ("QQ", Between("HDF", "RD")),
    ("BVWC", Between("PPDRT", "VBGKW")),
    ("NQJSM", Exact(ivec2(14480, 14918))),
    (
        "GPV",
        Relative {
            to: "TRB",
            offset: ivec2(-273, 34),
        },
    ),
    (
        "JKQRCW",
        Relative {
            to: "TPQHPK",
            offset: ivec2(-83, 102),
        },
    ),
    ("NNRHH", Between("PFN", "SCG")),
    ("CJGVVT", Exact(ivec2(10947, 10148))),
    (
        "DD",
        Relative {
            to: "VQHSSN",
            offset: ivec2(-111, -94),
        },
    ),
    ("GT", Between("VBMM", "DTJC")),
    (
        "MWS",
        Relative {
            to: "JCWKJV",
            offset: ivec2(-185, -75),
        },
    ),
    ("CVW", Between("FKBN", "BBMSN")),
    ("JPK", Between("MHFW", "DBFQ")),
    ("GR", Between("MWB", "WG")),
    ("T", Between("QDTTWS", "WKWFDF")),
    (
        "GJGTKC",
        Relative {
            to: "HGHTCJ",
            offset: ivec2(-65, -155),
        },
    ),
    (
        "NB",
        Relative {
            to: "VC",
            offset: ivec2(-57, 166),
        },
    ),
    ("FRHJG", Between("B", "WKWFDF")),
    ("HTFQCB", Between("RGVHD", "GK")),
    ("HCWPT", Exact(ivec2(10654, 11486))),
    ("RFG", Between("M", "VCFRB")),
    ("SNDC", Between("PPVDS", "JMMQVD")),
    (
        "CSMDV",
        Relative {
            to: "TSK",
            offset: ivec2(5, 25),
        },
    ),
    ("JNFSFG", Between("QNKFCT", "FBFNSQ")),
    (
        "PQF",
        Relative {
            to: "QGPPJ",
            offset: ivec2(195, -23),
        },
    ),
    ("WGPGJT", Between("HVJSTP", "KBBMCS")),
    ("BMHM", Exact(ivec2(14001, 15832))),
    ("PDQRH", Between("BGKJ", "WRQGJ")),
    ("JTNJPW", Between("CGVT", "VV")),
    (
        "HT",
        Relative {
            to: "JPWJM",
            offset: ivec2(282, 60),
        },
    ),
    (
        "HJQBTH",
        Relative {
            to: "PGPW",
            offset: ivec2(-79, 159),
        },
    ),
    (
        "WFWQV",
        Relative {
            to: "NFVNK",
            offset: ivec2(-223, 252),
        },
    ),
    (
        "TPCFWT",
        Relative {
            to: "THN",
            offset: ivec2(199, -86),
        },
    ),
    (
        "BHC",
        Relative {
            to: "HVMQ",
            offset: ivec2(-251, 436),
        },
    ),
    ("FRHJG", Between("VWPBRK", "KGFHF")),
    (
        "NHFQ",
        Relative {
            to: "DFB",
            offset: ivec2(125, 381),
        },
    ),
    (
        "MPG",
        Relative {
            to: "FKBN",
            offset: ivec2(-156, 20),
        },
    ),
    ("GR", Between("DMHF", "WG")),
    (
        "DQCM",
        Relative {
            to: "SFBNQP",
            offset: ivec2(-373, -93),
        },
    ),
    ("DD", Between("QMHTB", "QJQWF")),
    (
        "HPBV",
        Relative {
            to: "BPGNQ",
            offset: ivec2(50, -230),
        },
    ),
    (
        "JF",
        Relative {
            to: "KF",
            offset: ivec2(26, 245),
        },
    ),
    (
        "TSF",
        Relative {
            to: "BHGW",
            offset: ivec2(171, -144),
        },
    ),
    ("WSKBQJ", Between("HJW", "VDGJGV")),
    ("MWSNG", Between("PNVSNW", "PFQSDN")),
    ("NVS", Between("CCFB", "WPNHFS")),
    ("FBFNSQ", Between("NFVFJ", "QPNFSH")),
    ("NMBW", Between("HVTKF", "RRWMTR")),
    ("HFR", Exact(ivec2(15274, 15885))),
    ("KFD", Between("TK", "KMNGB")),
    (
        "RJ",
        Relative {
            to: "GT",
            offset: ivec2(140, 95),
        },
    ),
    ("KTMRM", Between("TPCFWT", "BWM")),
    ("FK", Between("RFSS", "BHMQ")),
    ("CWMJ", Between("DSTV", "FMQGD")),
    ("FSVKJT", Exact(ivec2(13989, 15683))),
    ("FJWWK", Between("TRCW", "MQWNK")),
    ("PTC", Between("VMRGTG", "JCM")),
    ("BVMVTR", Between("BFHR", "WWCPBQ")),
    (
        "BVQ",
        Relative {
            to: "DFTBF",
            offset: ivec2(-179, -76),
        },
    ),
    (
        "FPS",
        Relative {
            to: "BSSD",
            offset: ivec2(-339, -75),
        },
    ),
    (
        "RTPTM",
        Relative {
            to: "GN",
            offset: ivec2(-63, -162),
        },
    ),
    ("KWQ", Exact(ivec2(15393, 16422))),
    ("PTMBDT", Between("RFSS", "BB")),
    ("DRPSP", Exact(ivec2(11091, 10890))),
    (
        "PPCPVK",
        Relative {
            to: "BHB",
            offset: ivec2(-209, 97),
        },
    ),
    ("RWP", Between("VVQFQ", "JKFDT")),
    ("FQKC", Between("FWHRN", "FHDKV")),
    ("MCHVP", Between("QWS", "QCPCJM")),
    (
        "JDNWWW",
        Relative {
            to: "VBGKW",
            offset: ivec2(-436, -254),
        },
    ),
    ("QSGCW", Between("DKQTF", "PQWCV")),
    ("WJ", Between("BFFMKF", "DMRRSS")),
    ("NFVFJ", Between("NN", "TSSG")),
    (
        "KB",
        Relative {
            to: "RMRM",
            offset: ivec2(-92, -93),
        },
    ),
    (
        "CN",
        Relative {
            to: "KSFVC",
            offset: ivec2(-239, -55),
        },
    ),
    ("HD", Exact(ivec2(14166, 16665))),
    (
        "CCJJ",
        Relative {
            to: "HQD",
            offset: ivec2(-249, 77),
        },
    ),
    (
        "KGFHF",
        Relative {
            to: "CVQV",
            offset: ivec2(195, 274),
        },
    ),
    ("FWM", Between("RFJP", "HFR")),
    ("PPMM", Between("NVP", "GSN")),
    (
        "NPC",
        Relative {
            to: "TWGW",
            offset: ivec2(-108, -4),
        },
    ),
    (
        "SHQBC",
        Relative {
            to: "JNNVKG",
            offset: ivec2(-88, -20),
        },
    ),
    (
        "HBKRJ",
        Relative {
            to: "DDDM",
            offset: ivec2(-21, 294),
        },
    ),
    (
        "MW",
        Relative {
            to: "R",
            offset: ivec2(-355, 33),
        },
    ),
    ("GJMTQB", Exact(ivec2(10950, 10227))),
    (
        "HPQDG",
        Relative {
            to: "TPTG",
            offset: ivec2(-216, -28),
        },
    ),
    (
        "WNNHP",
        Relative {
            to: "KF",
            offset: ivec2(26, 245),
        },
    ),
    ("HFK", Between("HB", "C")),
    ("WHSM", Exact(ivec2(15121, 16551))),
    ("SFMS", Between("WPVD", "BB")),
    ("GJNVK", Exact(ivec2(14613, 15779))),
    (
        "TDMS",
        Relative {
            to: "TB",
            offset: ivec2(123, 140),
        },
    ),
    ("DKQTF", Between("WR", "MHNWFD")),
    (
        "SK",
        Relative {
            to: "HHQ",
            offset: ivec2(-149, 39),
        },
    ),
    ("NDBMJG", Between("DBM", "HJ")),
    ("KGPMPS", Between("QJKRCR", "DPQJM")),
    ("CGCQT", Between("RMTWC", "VSKJF")),
    (
        "THHSBM",
        Relative {
            to: "JNPHRC",
            offset: ivec2(-229, -150),
        },
    ),
    (
        "PRWHDV",
        Relative {
            to: "SBCG",
            offset: ivec2(-191, 24),
        },
    ),
    (
        "HS",
        Relative {
            to: "NQS",
            offset: ivec2(126, -63),
        },
    ),
    ("WRWN", Between("FPS", "PJDKQ")),
    ("MR", Between("KNK", "DVMDDD")),
    ("HRSB", Between("RGKRS", "JMFT")),
    ("JFGHM", Exact(ivec2(13455, 15969))),
    (
        "FRC",
        Relative {
            to: "HVMQ",
            offset: ivec2(-251, 436),
        },
    ),
    ("JNFSFG", Between("CC", "CWMJ")),
    ("MQFQRS", Between("VGR", "RFH")),
    ("CVW", Between("HH", "QQJF")),
    (
        "RHW",
        Relative {
            to: "MHQRGK",
            offset: ivec2(-178, 86),
        },
    ),
    ("GCRHG", Between("TQBK", "DK")),
    (
        "RQRFN",
        Relative {
            to: "FGFJV",
            offset: ivec2(236, 195),
        },
    ),
    ("NCQBQK", Exact(ivec2(14537, 16312))),
    (
        "GJHP",
        Relative {
            to: "WPNGS",
            offset: ivec2(-296, -107),
        },
    ),
    ("WWKHKD", Exact(ivec2(11393, 10995))),
    ("NFBTKR", Between("TTWCSK", "PTGF")),
    ("TVNW", Between("SHQBC", "GTFRMP")),
    (
        "SKMNM",
        Relative {
            to: "PCCDQ",
            offset: ivec2(-86, 12),
        },
    ),
    (
        "QHFKK",
        Relative {
            to: "VSQM",
            offset: ivec2(-204, 204),
        },
    ),
    (
        "DRM",
        Relative {
            to: "RWP",
            offset: ivec2(-290, -113),
        },
    ),
    ("JSD", Exact(ivec2(10268, 10997))),
    (
        "FKWMC",
        Relative {
            to: "VBRRF",
            offset: ivec2(-173, -102),
        },
    ),
    ("SPCQV", Between("SQWK", "PKP")),
    (
        "PHCHHK",
        Relative {
            to: "KSFVC",
            offset: ivec2(-239, -55),
        },
    ),
    (
        "BSVN",
        Relative {
            to: "CMPTQC",
            offset: ivec2(49, 39),
        },
    ),
    ("BRF", Between("TK", "KMNGB")),
    ("THHSBM", Between("PPCPVK", "DPJ")),
    ("BD", Exact(ivec2(14253, 15985))),
    ("JD", Exact(ivec2(13543, 16058))),
    ("HHW", Between("JVF", "WW")),
    ("SNBNK", Between("MCQRRN", "KWBTV")),
    ("VSQVB", Between("BDBC", "DF")),
    ("GVD", Exact(ivec2(10021, 11006))),
    ("FSHMF", Between("TMFW", "TP")),
    ("NG", Between("MD", "CJPH")),
    ("TRTT", Exact(ivec2(14687, 15840))),
    ("KDSJJS", Between("BPMQP", "RSV")),
    ("FSR", Between("QJGK", "KMM")),
    ("SSV", Between("BSJVPR", "SDPR")),
    ("DDRP", Between("TV", "CKBRGP")),
    (
        "THF",
        Relative {
            to: "WT",
            offset: ivec2(203, -94),
        },
    ),
    (
        "DH",
        Relative {
            to: "CWFMB",
            offset: ivec2(-233, -405),
        },
    ),
    (
        "GFSMPM",
        Relative {
            to: "GWQ",
            offset: ivec2(36, 141),
        },
    ),
    ("GCMQSC", Between("GPGK", "BDTT")),
    (
        "PC",
        Relative {
            to: "RHF",
            offset: ivec2(117, -91),
        },
    ),
    (
        "RF",
        Relative {
            to: "K",
            offset: ivec2(172, -156),
        },
    ),
    ("TMM", Between("BTJCSR", "CM")),
    ("HSN", Between("GV", "VSKJF")),
    (
        "GCRHG",
        Relative {
            to: "R",
            offset: ivec2(-355, 33),
        },
    ),
    ("QMHTB", Exact(ivec2(13985, 15659))),
    ("CWWBJ", Between("JNJWDG", "MKQV")),
    ("PDQRH", Between("GMV", "WJDGNG")),
    ("CSTST", Between("FTDWCS", "KBBD")),
    ("TKSG", Between("DDFK", "FTWN")),
    (
        "JCC",
        Relative {
            to: "DTV",
            offset: ivec2(-126, 63),
        },
    ),
    ("WPCWW", Exact(ivec2(14738, 15427))),
    (
        "RP",
        Relative {
            to: "PFJBGM",
            offset: ivec2(-2, 169),
        },
    ),
    ("JG", Exact(ivec2(10380, 10235))),
    (
        "GVKBPB",
        Relative {
            to: "HSNDD",
            offset: ivec2(153, 104),
        },
    ),
    ("NCRD", Exact(ivec2(10408, 11561))),
    (
        "RTJHBQ",
        Relative {
            to: "DH",
            offset: ivec2(65, 277),
        },
    ),
    ("KRCV", Between("KDG", "HKBTHS")),
    ("DCTK", Between("DT", "HDBNP")),
    ("FS", Between("VF", "DS")),
    ("JWCGS", Between("RT", "WKVSMF")),
    ("JWNBR", Exact(ivec2(11399, 10520))),
    (
        "GQN",
        Relative {
            to: "QMGRNN",
            offset: ivec2(65, 155),
        },
    ),
    ("VVKRP", Between("CMPTQC", "JBKMMV")),
    (
        "JRNSJ",
        Relative {
            to: "PMM",
            offset: ivec2(-70, -62),
        },
    ),
    ("JVV", Between("HKR", "HDWR")),
    ("KKFV", Exact(ivec2(14441, 14962))),
    ("WGCNDH", Exact(ivec2(10786, 10781))),
    (
        "CGN",
        Relative {
            to: "WKFP",
            offset: ivec2(-31, 96),
        },
    ),
    ("WDRJHB", Between("BDG", "PN")),
    (
        "HCGP",
        Relative {
            to: "NHM",
            offset: ivec2(-180, 148),
        },
    ),
    ("MWHPN", Between("CKDRQ", "VTP")),
    ("SFKN", Between("QKRQNP", "GKS")),
    (
        "HDM",
        Relative {
            to: "VTDKM",
            offset: ivec2(-126, 149),
        },
    ),
    ("PQDRV", Between("TQTSM", "RSSJ")),
    (
        "SWD",
        Relative {
            to: "QVQHWQ",
            offset: ivec2(-54, -17),
        },
    ),
    ("CBGJCR", Between("VVVB", "PDBB")),
    ("WJH", Between("GCFC", "TMM")),
    (
        "PSCBS",
        Relative {
            to: "JB",
            offset: ivec2(211, 158),
        },
    ),
    (
        "VVJ",
        Relative {
            to: "FD",
            offset: ivec2(-80, -2),
        },
    ),
    (
        "DSTV",
        Relative {
            to: "VP",
            offset: ivec2(99, 108),
        },
    ),
    (
        "BNJPFG",
        Relative {
            to: "WMVVNM",
            offset: ivec2(-47, -104),
        },
    ),
    ("TNCD", Between("MWNF", "KQ")),
    ("JNFSFG", Between("VC", "QNKFCT")),
    (
        "RQRFN",
        Relative {
            to: "KV",
            offset: ivec2(236, 195),
        },
    ),
    (
        "MPG",
        Relative {
            to: "KKFV",
            offset: ivec2(-156, 20),
        },
    ),
    (
        "JBM",
        Relative {
            to: "TTWFC",
            offset: ivec2(-242, 16),
        },
    ),
    ("FCP", Exact(ivec2(14536, 14211))),
    ("CWMJ", Between("DSTV", "CPKGR")),
    (
        "PR",
        Relative {
            to: "THWMF",
            offset: ivec2(-154, -260),
        },
    ),
    (
        "NFW",
        Relative {
            to: "TH",
            offset: ivec2(104, 49),
        },
    ),
    (
        "CSMWFT",
        Relative {
            to: "WCBGFM",
            offset: ivec2(296, 303),
        },
    ),
    ("VGRNKJ", Between("FJD", "JP")),
    (
        "CD",
        Relative {
            to: "HS",
            offset: ivec2(56, 250),
        },
    ),
    ("WBPTV", Between("PN", "CKBT")),
    ("NTRMFC", Exact(ivec2(15056, 14993))),
    ("TBCTF", Between("QK", "PR")),
    (
        "FSNFHC",
        Relative {
            to: "SSMV",
            offset: ivec2(50, 61),
        },
    ),
];
