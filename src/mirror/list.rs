//! 内置镜像列表，参考 LinuxMirrors 的分组：中国大陆默认、教育网、海外。

use crate::constants::{
    ALIYUN_MIRROR_HOST, CTYUN_MIRROR_HOST, HUAWEICLOUD_MIRROR_HOST, TENCENT_MIRROR_HOST,
    VOLCES_MIRROR_HOST,
};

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
    pub id: &'static str,
    pub label: &'static str,
    pub host: &'static str,
}

impl Mirror {
    const fn new(id: &'static str, label: &'static str, host: &'static str) -> Self {
        Self { id, label, host }
    }
}

const DEFAULT_MIRRORS: &[Mirror] = &[
    Mirror::new("aliyun", "阿里云", ALIYUN_MIRROR_HOST),
    Mirror::new("tencent", "腾讯云", TENCENT_MIRROR_HOST),
    Mirror::new("huaweicloud", "华为云", HUAWEICLOUD_MIRROR_HOST),
    Mirror::new("cmecloud", "移动云", "mirrors.cmecloud.cn"),
    Mirror::new("ctyun", "天翼云", CTYUN_MIRROR_HOST),
    Mirror::new("netease", "网易", "mirrors.163.com"),
    Mirror::new("volces", "火山引擎", VOLCES_MIRROR_HOST),
    Mirror::new("tuna", "清华大学", "mirrors.tuna.tsinghua.edu.cn"),
    Mirror::new("pku", "北京大学", "mirrors.pku.edu.cn"),
    Mirror::new("zju", "浙江大学", "mirrors.zju.edu.cn"),
    Mirror::new("nju", "南京大学", "mirrors.nju.edu.cn"),
    Mirror::new("lzu", "兰州大学", "mirror.lzu.edu.cn"),
    Mirror::new("sjtu", "上海交通大学", "mirror.sjtu.edu.cn"),
    Mirror::new("hust", "华中科技大学", "mirrors.hust.edu.cn"),
    Mirror::new("ustc", "中国科学技术大学", "mirrors.ustc.edu.cn"),
    Mirror::new("iscas", "中科院软件所", "mirror.iscas.ac.cn"),
    Mirror::new("cstcloud", "中国科技云", "mirrors.cstcloud.cn"),
];

const EDU_MIRRORS: &[Mirror] = &[
    Mirror::new("pku", "北京大学", "mirrors.pku.edu.cn"),
    Mirror::new("bfsu", "北京外国语大学", "mirrors.bfsu.edu.cn"),
    Mirror::new("cqu", "重庆大学", "mirrors.cqu.edu.cn"),
    Mirror::new("cqupt", "重庆邮电大学", "mirrors.cqupt.edu.cn"),
    Mirror::new("hust", "华中科技大学", "mirrors.hust.edu.cn"),
    Mirror::new("jlu", "吉林大学", "mirrors.jlu.edu.cn"),
    Mirror::new("jcut", "江苏科技大学", "mirrors.jcut.edu.cn"),
    Mirror::new("lzu", "兰州大学", "mirror.lzu.edu.cn"),
    Mirror::new("nju", "南京大学", "mirrors.nju.edu.cn"),
    Mirror::new("njtech", "南京工业大学", "mirrors.njtech.edu.cn"),
    Mirror::new("njupt", "南京邮电大学", "mirrors.njupt.edu.cn"),
    Mirror::new("sustech", "南方科技大学", "mirrors.sustech.edu.cn"),
    Mirror::new("nyist", "南阳理工学院", "mirror.nyist.edu.cn"),
    Mirror::new("qlu", "齐鲁工业大学", "mirrors.qlu.edu.cn"),
    Mirror::new("tuna", "清华大学", "mirrors.tuna.tsinghua.edu.cn"),
    Mirror::new("sdu", "山东大学", "mirrors.sdu.edu.cn"),
    Mirror::new("sjtu", "上海交通大学", "mirror.sjtu.edu.cn"),
    Mirror::new("sjtug", "上海交通大学 SJTUG", "mirrors.sjtug.sjtu.edu.cn"),
    Mirror::new("wsyu", "武昌首义学院", "mirrors.wsyu.edu.cn"),
    Mirror::new("xjtu", "西安交通大学", "mirrors.xjtu.edu.cn"),
    Mirror::new("nwafu", "西北农林科技大学", "mirrors.nwafu.edu.cn"),
    Mirror::new("zju", "浙江大学", "mirrors.zju.edu.cn"),
    Mirror::new("ustc", "中国科学技术大学", "mirrors.ustc.edu.cn"),
    Mirror::new("cernet", "中国教育和科研计算机网", "mirrors.cernet.edu.cn"),
];

const ABROAD_MIRRORS: &[Mirror] = &[
    Mirror::new("xtom-hk", "xtom.hk", "mirrors.xtom.hk"),
    Mirror::new("01link-hk", "01link.hk", "mirror.01link.hk"),
    Mirror::new("nus-sg", "NUS Singapore", "download.nus.edu.sg/mirror"),
    Mirror::new("sg-gs", "sg.gs", "mirror.sg.gs"),
    Mirror::new("xtom-sg", "xtom.sg", "mirrors.xtom.sg"),
    Mirror::new("nchc", "NCHC Taiwan", "free.nchc.org.tw"),
    Mirror::new("ossplanet", "ossplanet", "mirror.ossplanet.net"),
    Mirror::new("nycu", "NYCU", "linux.cs.nycu.edu.tw"),
    Mirror::new("twds", "twds.com.tw", "mirror.twds.com.tw"),
    Mirror::new("siwoo", "siwoo.org", "mirror.siwoo.org"),
    Mirror::new("kaist", "KAIST", "ftp.kaist.ac.kr"),
    Mirror::new("elice", "elice.io", "mirror.elice.io"),
    Mirror::new("icscoe", "icscoe.jp", "ftp.udx.icscoe.jp/Linux"),
    Mirror::new("jaist", "JAIST", "ftp.jaist.ac.jp/pub/Linux"),
    Mirror::new(
        "yamagata",
        "Yamagata",
        "linux2.yz.yamagata-u.ac.jp/pub/Linux",
    ),
    Mirror::new("xtom-jp", "xtom.jp", "mirrors.xtom.jp"),
    Mirror::new("hashy0917", "hashy0917", "mirror.hashy0917.net"),
    Mirror::new("gbnetwork", "gbnetwork", "mirrors.gbnetwork.com"),
    Mirror::new("kku", "KKU", "mirror.kku.ac.th"),
    Mirror::new("vorboss", "vorboss", "mirror.vorboss.net"),
    Mirror::new("dogado", "dogado.de", "mirror.dogado.de"),
    Mirror::new("xtom-de", "xtom.de", "mirrors.xtom.de"),
    Mirror::new("rwth", "RWTH Aachen", "ftp.halifax.rwth-aachen.de"),
    Mirror::new("agdsn", "AG DSN", "ftp.agdsn.de"),
    Mirror::new("in2p3", "IN2P3", "mirror.in2p3.fr/pub/linux"),
    Mirror::new("ircam", "IRCAM", "mirrors.ircam.fr/pub"),
    Mirror::new("crans", "CRANS", "eclats.crans.org"),
    Mirror::new("crihan", "CRIHAN", "ftp.crihan.fr"),
    Mirror::new("xtom-nl", "xtom.nl", "mirrors.xtom.nl"),
    Mirror::new("kernel-eu", "kernel.org EU", "eu.edge.kernel.org"),
    Mirror::new("xtom-ee", "xtom.ee", "mirrors.xtom.ee"),
    Mirror::new("netsite", "netsite.dk", "mirror.netsite.dk"),
    Mirror::new("dotsrc", "dotsrc.org", "mirrors.dotsrc.org"),
    Mirror::new("accum", "accum.se", "mirror.accum.se"),
    Mirror::new("lysator", "Lysator", "ftp.lysator.liu.se"),
    Mirror::new("yandex", "Yandex", "mirror.yandex.ru"),
    Mirror::new("belnet", "Belnet", "ftp.belnet.be/mirror"),
    Mirror::new("muni", "MUNI", "ftp.fi.muni.cz/pub/linux"),
    Mirror::new("cvut", "CVUT", "ftp.sh.cvut.cz"),
    Mirror::new("karneval", "Karneval", "mirror.karneval.cz/pub/linux"),
    Mirror::new("kernel", "kernel.org", "mirrors.kernel.org"),
    Mirror::new("mit", "MIT", "mirrors.mit.edu"),
    Mirror::new("princeton", "Princeton", "mirror.math.princeton.edu/pub"),
    Mirror::new("osuosl", "OSUOSL", "ftp-chi.osuosl.org/pub"),
    Mirror::new("fcix", "FCIX", "mirror.fcix.net"),
    Mirror::new("xtom-us", "xtom.com", "mirrors.xtom.com"),
    Mirror::new("steadfast", "Steadfast", "mirror.steadfast.net"),
    Mirror::new("ubc", "UBC", "mirror.it.ubc.ca"),
    Mirror::new("xenyth", "xenyth.net", "mirror.xenyth.net"),
    Mirror::new("switch", "Switch", "mirrors.switch.ca"),
    Mirror::new("rnp", "RNP", "mirror.pop-sc.rnp.br/mirror"),
    Mirror::new("uepg", "UEPG", "mirror.uepg.br"),
    Mirror::new("fcix-syd", "FCIX Sydney", "gsl-syd.mm.fcix.net"),
    Mirror::new("aarnet", "AARNet", "mirror.aarnet.edu.au/pub"),
    Mirror::new("datamossa", "DataMossa", "mirror.datamossa.io"),
    Mirror::new("amaze", "Amaze", "mirror.amaze.com.au"),
    Mirror::new("xtom-au", "xtom.au", "mirrors.xtom.au"),
    Mirror::new("fsmg", "FSMG", "mirror.fsmg.org.nz"),
    Mirror::new("liquid", "Liquid Telecom", "mirror.liquidtelecom.com"),
    Mirror::new(
        "dimensiondata",
        "Dimension Data",
        "mirror.dimensiondata.com",
    ),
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

/// 在所有分组中按 id 查找镜像（忽略大小写）。
pub fn find_by_id(id: &str) -> Option<&'static Mirror> {
    Group::all()
        .into_iter()
        .flat_map(mirrors)
        .find(|mirror| mirror.id.eq_ignore_ascii_case(id))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_consistent() {
        let mut seen: Vec<(&'static str, &'static str)> = Vec::new();
        for mirror in Group::all().into_iter().flat_map(mirrors) {
            match seen.iter().find(|(id, _)| *id == mirror.id) {
                Some((_, host)) => {
                    assert_eq!(*host, mirror.host, "id {} maps to two hosts", mirror.id);
                }
                None => seen.push((mirror.id, mirror.host)),
            }
        }
    }

    #[test]
    fn finds_mirror_by_id_case_insensitively() {
        let mirror = find_by_id("ALIYUN").expect("aliyun source");
        assert_eq!(mirror.host, "mirrors.aliyun.com");
        assert!(find_by_id("nonexistent-id").is_none());
    }

    #[test]
    fn known_hosts_are_deduplicated() {
        let hosts = known_hosts();
        let mut sorted = hosts.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(hosts.len(), sorted.len());
        assert!(hosts.contains(&"mirrors.aliyun.com"));
    }
}
