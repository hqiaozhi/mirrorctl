//! 内置镜像列表，参考 LinuxMirrors 的分组：中国大陆默认、教育网、海外。

/// 镜像分组。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// 中国大陆默认。
    Default,
    /// 中国大陆教育网。
    Edu,
    /// 境外及海外。
    Abroad,
}

impl Group {
    /// 分组展示名称。
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default (China)",
            Self::Edu => "edu (China)",
            Self::Abroad => "abroad",
        }
    }

    /// 解析分组名称。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.to_ascii_lowercase().as_str() {
            "default" | "cn" | "china" => Some(Self::Default),
            "edu" => Some(Self::Edu),
            "abroad" | "overseas" | "global" => Some(Self::Abroad),
            _ => None,
        }
    }

    /// 全部分组。
    pub fn all() -> [Self; 3] {
        [Self::Default, Self::Edu, Self::Abroad]
    }
}

/// 一个镜像源条目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mirror {
    pub host: &'static str,
    pub label: &'static str,
}

const DEFAULT_MIRRORS: &[Mirror] = &[
    Mirror {
        host: "mirrors.aliyun.com",
        label: "阿里云",
    },
    Mirror {
        host: "mirrors.tencent.com",
        label: "腾讯云",
    },
    Mirror {
        host: "mirrors.huaweicloud.com",
        label: "华为云",
    },
    Mirror {
        host: "mirrors.cmecloud.cn",
        label: "移动云",
    },
    Mirror {
        host: "mirrors.ctyun.cn",
        label: "天翼云",
    },
    Mirror {
        host: "mirrors.163.com",
        label: "网易",
    },
    Mirror {
        host: "mirrors.volces.com",
        label: "火山引擎",
    },
    Mirror {
        host: "mirrors.tuna.tsinghua.edu.cn",
        label: "清华大学",
    },
    Mirror {
        host: "mirrors.pku.edu.cn",
        label: "北京大学",
    },
    Mirror {
        host: "mirrors.zju.edu.cn",
        label: "浙江大学",
    },
    Mirror {
        host: "mirrors.nju.edu.cn",
        label: "南京大学",
    },
    Mirror {
        host: "mirror.lzu.edu.cn",
        label: "兰州大学",
    },
    Mirror {
        host: "mirror.sjtu.edu.cn",
        label: "上海交通大学",
    },
    Mirror {
        host: "mirrors.hust.edu.cn",
        label: "华中科技大学",
    },
    Mirror {
        host: "mirrors.ustc.edu.cn",
        label: "中国科学技术大学",
    },
    Mirror {
        host: "mirror.iscas.ac.cn",
        label: "中科院软件所",
    },
    Mirror {
        host: "mirrors.cstcloud.cn",
        label: "中国科技云",
    },
];

const EDU_MIRRORS: &[Mirror] = &[
    Mirror {
        host: "mirrors.pku.edu.cn",
        label: "北京大学",
    },
    Mirror {
        host: "mirrors.bfsu.edu.cn",
        label: "北京外国语大学",
    },
    Mirror {
        host: "mirrors.cqu.edu.cn",
        label: "重庆大学",
    },
    Mirror {
        host: "mirrors.cqupt.edu.cn",
        label: "重庆邮电大学",
    },
    Mirror {
        host: "mirrors.hust.edu.cn",
        label: "华中科技大学",
    },
    Mirror {
        host: "mirrors.jlu.edu.cn",
        label: "吉林大学",
    },
    Mirror {
        host: "mirrors.jcut.edu.cn",
        label: "江苏科技大学",
    },
    Mirror {
        host: "mirror.lzu.edu.cn",
        label: "兰州大学",
    },
    Mirror {
        host: "mirrors.nju.edu.cn",
        label: "南京大学",
    },
    Mirror {
        host: "mirrors.njtech.edu.cn",
        label: "南京工业大学",
    },
    Mirror {
        host: "mirrors.njupt.edu.cn",
        label: "南京邮电大学",
    },
    Mirror {
        host: "mirrors.sustech.edu.cn",
        label: "南方科技大学",
    },
    Mirror {
        host: "mirror.nyist.edu.cn",
        label: "南阳理工学院",
    },
    Mirror {
        host: "mirrors.qlu.edu.cn",
        label: "齐鲁工业大学",
    },
    Mirror {
        host: "mirrors.tuna.tsinghua.edu.cn",
        label: "清华大学",
    },
    Mirror {
        host: "mirrors.sdu.edu.cn",
        label: "山东大学",
    },
    Mirror {
        host: "mirror.sjtu.edu.cn",
        label: "上海交通大学",
    },
    Mirror {
        host: "mirrors.sjtug.sjtu.edu.cn",
        label: "上海交通大学 SJTUG",
    },
    Mirror {
        host: "mirrors.wsyu.edu.cn",
        label: "武昌首义学院",
    },
    Mirror {
        host: "mirrors.xjtu.edu.cn",
        label: "西安交通大学",
    },
    Mirror {
        host: "mirrors.nwafu.edu.cn",
        label: "西北农林科技大学",
    },
    Mirror {
        host: "mirrors.zju.edu.cn",
        label: "浙江大学",
    },
    Mirror {
        host: "mirrors.ustc.edu.cn",
        label: "中国科学技术大学",
    },
    Mirror {
        host: "mirrors.cernet.edu.cn",
        label: "中国教育和科研计算机网",
    },
];

const ABROAD_MIRRORS: &[Mirror] = &[
    Mirror {
        host: "mirrors.xtom.hk",
        label: "xtom.hk",
    },
    Mirror {
        host: "mirror.01link.hk",
        label: "01link.hk",
    },
    Mirror {
        host: "download.nus.edu.sg/mirror",
        label: "NUS Singapore",
    },
    Mirror {
        host: "mirror.sg.gs",
        label: "sg.gs",
    },
    Mirror {
        host: "mirrors.xtom.sg",
        label: "xtom.sg",
    },
    Mirror {
        host: "free.nchc.org.tw",
        label: "NCHC Taiwan",
    },
    Mirror {
        host: "mirror.ossplanet.net",
        label: "ossplanet",
    },
    Mirror {
        host: "linux.cs.nycu.edu.tw",
        label: "NYCU",
    },
    Mirror {
        host: "mirror.twds.com.tw",
        label: "twds.com.tw",
    },
    Mirror {
        host: "mirror.siwoo.org",
        label: "siwoo.org",
    },
    Mirror {
        host: "ftp.kaist.ac.kr",
        label: "KAIST",
    },
    Mirror {
        host: "mirror.elice.io",
        label: "elice.io",
    },
    Mirror {
        host: "ftp.udx.icscoe.jp/Linux",
        label: "icscoe.jp",
    },
    Mirror {
        host: "ftp.jaist.ac.jp/pub/Linux",
        label: "JAIST",
    },
    Mirror {
        host: "linux2.yz.yamagata-u.ac.jp/pub/Linux",
        label: "Yamagata",
    },
    Mirror {
        host: "mirrors.xtom.jp",
        label: "xtom.jp",
    },
    Mirror {
        host: "mirror.hashy0917.net",
        label: "hashy0917",
    },
    Mirror {
        host: "mirrors.gbnetwork.com",
        label: "gbnetwork",
    },
    Mirror {
        host: "mirror.kku.ac.th",
        label: "KKU",
    },
    Mirror {
        host: "mirror.vorboss.net",
        label: "vorboss",
    },
    Mirror {
        host: "mirror.dogado.de",
        label: "dogado.de",
    },
    Mirror {
        host: "mirrors.xtom.de",
        label: "xtom.de",
    },
    Mirror {
        host: "ftp.halifax.rwth-aachen.de",
        label: "RWTH Aachen",
    },
    Mirror {
        host: "ftp.agdsn.de",
        label: "AG DSN",
    },
    Mirror {
        host: "mirror.in2p3.fr/pub/linux",
        label: "IN2P3",
    },
    Mirror {
        host: "mirrors.ircam.fr/pub",
        label: "IRCAM",
    },
    Mirror {
        host: "eclats.crans.org",
        label: "CRANS",
    },
    Mirror {
        host: "ftp.crihan.fr",
        label: "CRIHAN",
    },
    Mirror {
        host: "mirrors.xtom.nl",
        label: "xtom.nl",
    },
    Mirror {
        host: "eu.edge.kernel.org",
        label: "kernel.org EU",
    },
    Mirror {
        host: "mirrors.xtom.ee",
        label: "xtom.ee",
    },
    Mirror {
        host: "mirror.netsite.dk",
        label: "netsite.dk",
    },
    Mirror {
        host: "mirrors.dotsrc.org",
        label: "dotsrc.org",
    },
    Mirror {
        host: "mirror.accum.se",
        label: "accum.se",
    },
    Mirror {
        host: "ftp.lysator.liu.se",
        label: "Lysator",
    },
    Mirror {
        host: "mirror.yandex.ru",
        label: "Yandex",
    },
    Mirror {
        host: "ftp.belnet.be/mirror",
        label: "Belnet",
    },
    Mirror {
        host: "ftp.fi.muni.cz/pub/linux",
        label: "MUNI",
    },
    Mirror {
        host: "ftp.sh.cvut.cz",
        label: "CVUT",
    },
    Mirror {
        host: "mirror.karneval.cz/pub/linux",
        label: "Karneval",
    },
    Mirror {
        host: "mirrors.kernel.org",
        label: "kernel.org",
    },
    Mirror {
        host: "mirrors.mit.edu",
        label: "MIT",
    },
    Mirror {
        host: "mirror.math.princeton.edu/pub",
        label: "Princeton",
    },
    Mirror {
        host: "ftp-chi.osuosl.org/pub",
        label: "OSUOSL",
    },
    Mirror {
        host: "mirror.fcix.net",
        label: "FCIX",
    },
    Mirror {
        host: "mirrors.xtom.com",
        label: "xtom.com",
    },
    Mirror {
        host: "mirror.steadfast.net",
        label: "Steadfast",
    },
    Mirror {
        host: "mirror.it.ubc.ca",
        label: "UBC",
    },
    Mirror {
        host: "mirror.xenyth.net",
        label: "xenyth.net",
    },
    Mirror {
        host: "mirrors.switch.ca",
        label: "Switch",
    },
    Mirror {
        host: "mirror.pop-sc.rnp.br/mirror",
        label: "RNP",
    },
    Mirror {
        host: "mirror.uepg.br",
        label: "UEPG",
    },
    Mirror {
        host: "gsl-syd.mm.fcix.net",
        label: "FCIX Sydney",
    },
    Mirror {
        host: "mirror.aarnet.edu.au/pub",
        label: "AARNet",
    },
    Mirror {
        host: "mirror.datamossa.io",
        label: "DataMossa",
    },
    Mirror {
        host: "mirror.amaze.com.au",
        label: "Amaze",
    },
    Mirror {
        host: "mirrors.xtom.au",
        label: "xtom.au",
    },
    Mirror {
        host: "mirror.fsmg.org.nz",
        label: "FSMG",
    },
    Mirror {
        host: "mirror.liquidtelecom.com",
        label: "Liquid Telecom",
    },
    Mirror {
        host: "mirror.dimensiondata.com",
        label: "Dimension Data",
    },
];

/// 返回指定分组的镜像列表。
pub fn mirrors(group: Group) -> &'static [Mirror] {
    match group {
        Group::Default => DEFAULT_MIRRORS,
        Group::Edu => EDU_MIRRORS,
        Group::Abroad => ABROAD_MIRRORS,
    }
}

/// 在所有分组中按 host 查找镜像。
pub fn find(host: &str) -> Option<&'static Mirror> {
    Group::all()
        .into_iter()
        .flat_map(mirrors)
        .find(|mirror| mirror.host == host)
}

/// 所有分组去重后的 host 列表，用于自选未收录的镜像校验。
pub fn known_hosts() -> Vec<&'static str> {
    let mut hosts = Vec::new();
    for group in Group::all() {
        for mirror in mirrors(group) {
            if !hosts.contains(&mirror.host) {
                hosts.push(mirror.host);
            }
        }
    }
    hosts
}
