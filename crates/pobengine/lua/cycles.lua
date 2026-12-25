-- Vòng đánh của từng skill: đòn nào nối đòn nào, đòn nào đi kèm, thứ gì cần điều kiện. Dùng ở `CYCLE` trong runeglass_pob.lua.
-- PoB chỉ cho DPS của MỘT phần skill. Bảng này nói cách ghép các phần thành sát thương thật lên một mục tiêu đứng yên (boss).
-- Nguồn: mô tả và dòng chỉ số trong từ điển game (crates/buildgen/data/codex/skills.json), nhãn phần skill trong dữ liệu PoB.
-- Skill có nhiều phần mà mô tả không nói rõ thì KHÔNG đoán: không ghi vào đây, app dùng số của
-- phần PoB và báo là chưa rõ cách ghép.
--
-- Khoá là id skill của PoB. Mỗi mục:
--   seq    đòn nối nhau, mỗi đòn chiếm thời gian đánh riêng: {nhãn, số lần, hits = số nhát trúng mỗi lần (PoB chỉ tính một),
--          dual = thay cho hits khi cầm hai vũ khí, time = giây mỗi lần, khi nhịp của PoB là nhịp nhát trúng chứ không phải nhịp ra đòn}
--   also   đi kèm mỗi lần đánh, không tốn thêm thời gian: {nhãn, hits, delay = giây chờ, per = "cycle" nếu một lần mỗi vòng}
--   lasting sát thương kéo dài có sẵn trên mục tiêu, không cộng dồn theo số lần đánh: {nhãn}
--   others chỉ trúng quái khác quanh mục tiêu: {nhãn}. Tính vào dọn quái, không tính vào DPS
--   wait   số nhịp đánh phải dành cho skill khác trong mỗi vòng (skill kích nổ)
--   uses   skill khác mà vòng này cần, để nói cho người chơi: "detonator", "timing", "shades"
--   fed    thay cho các mục trên khi build có skill gây Engulfed in Darkness
--   ambush đòn khi Ambush gồm những phần nào, khi PoB không có phần riêng tên "Ambushing": {{nhãn, dual = số nhát khi cầm hai vũ khí}}
--   counts chỉ số PoB bỏ qua mà bảng này đã tính, để app không báo là còn thiếu
--   needs  phần chỉ có khi đủ điều kiện, chưa tính: {[nhãn] = mã điều kiện}
CYCLES = {
	-- Chuỗi đòn
	TempestFlurryPlayer = { seq = { { "Normal Strikes", 2 }, { "Third Strike", 1, hits = 3 }, { "Fourth Strike", 1 } } },
	IceStrikePlayer = { seq = { { "Normal Strikes", 2 }, { "Third Strike", 1 } } },
	RapidAssaultPlayer = { seq = { { "Normal Strikes", 5 }, { "Final Strike", 1 } }, needs = { Explosion = "detonator" } },
	PerforatePlayer = { seq = { { "Strikes", 2 }, { "Drill", 1, time = 0.8 } }, needs = { ["Blood Waves"] = "ready", ["Sand Disks"] = "ready" } },
	-- Cầm hai vũ khí thì đòn 1 và đòn 3 trúng bằng cả hai: 5 nhát cho 3 đòn. Đòn 3 tạo một Shade lướt qua quái.
	ShadowAssaultPlayer = { seq = { { "Strikes", 3, dual = 5 / 3 } }, also = { { "Shade Dash", per = "cycle" } }, uses = "shades",
		-- Ambush: đánh ngay đòn 3.
		ambush = { { "Strikes", dual = 2 }, { "Shade Dash" } }, counts = { "display_attack_X_hits_with_both_weapons_while_dual_wielding", "active_skill_skips_to_final_strike_when_ambushing" } },
	RollingSlamPlayer = { seq = { { "First Slam", 1 }, { "Second Slam", 1 } } },

	-- Đòn trễ hoặc vụ nổ đi kèm mỗi lần đánh
	StormcallerArrowPlayer = { seq = { { "Arrow", 1 } }, also = { { "Bolt", delay = 1.5 } } },
	EarthquakePlayer = { seq = { { "Impact", 1 } }, also = { { "Aftershock", delay = 4 } } },
	SiegeCascadePlayer = { seq = { { "Impact", 1 } }, also = { { "Explosion", delay = 1 } } },
	EssenceDrainPlayer = { seq = { { "Projectile", 1 } }, lasting = { { "Damage over Time" } } },
	TornadoShotPlayer = { seq = { { "Impact", 1 } }, lasting = { { "Tornado" } } },
	VineArrowPlayer = { seq = { { "Impact", 1 } }, lasting = { { "Vines" } } },
	StormLancePlayer = { seq = { { "Projectile", 1 } }, lasting = { { "Lodged Spear" } }, needs = { ["Frenzy-Charged"] = "frenzy", Detonation = "detonator" } },
	-- PoB đã cộng mỗi tầng một aftershock ngay trong phần Impact.
	SuperchargedSlamPlayer = { seq = { { "Impact", 1 } } },
	PerfectStrikePlayer = { seq = { { "Perfect Strike", 1 } }, uses = "timing" },

	-- Cần skill khác kích nổ: một nhịp dành cho skill đó
	GasArrowPlayer = { seq = { { "Arrow", 1 } }, also = { { "Explosion" } }, wait = 1, uses = "detonator" },
	StormblastBoltsPlayer = { seq = { { "Impact", 1 } }, needs = { Explosion = "detonator" } },

	-- Phần phụ chỉ trúng quái khác
	LightningArrowPlayer = { seq = { { "Projectile", 1 } }, others = { { "Beam" } } },
	LightningSpearPlayer = { seq = { { "Spear", 1 } }, others = { { "Lightning Bolts" } } },
	GalvanicRoundsPlayer = { seq = { { "Projectile", 1 } }, others = { { "Beam" } } },
	IceShotPlayer = { seq = { { "Arrow", 1 } }, others = { { "Shards" } } },
	MoltenBlastPlayer = { seq = { { "Projectile", 1 } }, others = { { "Shrapnel" } } },

	-- Phần mạnh chỉ có khi đủ điều kiện
	FangsOfFrostPlayer = { seq = { { "Stab", 1 } }, needs = { Explosion = "parried" } },
	ChannelledBloodiedBladePlayer = { seq = { { "Strikes", 1 } }, needs = { Explosion = "parried" } },
	BoneshatterPlayer = { seq = { { "Initial Strike", 1 } }, needs = { Shockwave = "primed" } },
	WingBlastPlayer = { seq = { { "Wing Blast", 1 } }, needs = { Shockwave = "primed" } },
	FallingThunderPlayer = { seq = { { "Melee", 1 } }, needs = { Projectile = "power" } },
	GlacialLancePlayer = { seq = { { "Spear", 1 } }, needs = { Explosion = "frenzy" } },
	ChannelledSandScourPlayer = { seq = { { "Strike", 1 } }, needs = { ["Sand Disks"] = "frenzy" } },
	WhirlwindLancePlayer = { seq = { { "Spear", 1 } }, needs = { Whirlwind = "collapse" } },
	FuriousSlamPlayer = { seq = { { "Base", 1 } }, needs = { Enraged = "rage" } },
	ChargedSlashPlayer = { seq = { { "Base", 1 } }, needs = { ["Readied Spin"] = "ready", Projectiles = "ready" } },
	PlasmaBlastPlayer = { seq = { { "Projectile", 1 } }, needs = { Explosion = "terrain" } },
	FrostboltPlayer = { seq = { { "Projectile", 1 } }, needs = { Explosion = "terrain" } },
	FirestormPlayer = { seq = { { "Firestorm", 1 } }, needs = { ["Ice Bolts"] = "infusion", ["Lightning Bolts"] = "infusion" } },
	CometPlayer = { seq = { { "Comet", 1 } }, needs = { ["Fire-Infused"] = "infusion" } },
	SparkPlayer = { seq = { { "Base", 1 } }, needs = { ["Cold-Infused"] = "infusion" } },
	IceNovaPlayer = { seq = { { "Ice Nova", 1 } }, needs = { ["Cold-Infused"] = "infusion" } },
	EarthshatterPlayer = { seq = { { "Slam", 1 } }, needs = { Explosion = "warcry" } },
	BladeOfNightPlayer = { seq = { { "Normal Strikes", 1 } }, needs = { Ambushing = "stealth", ["Grasp of Darkness"] = "engulfed" } },
	-- Xoay hai vòng, mỗi vòng một nhát; cầm hai vũ khí thêm một nhát tay chính.
	ShadowExtractionPlayer = { seq = { { "Shadow Extraction", 1, hits = 2, dual = 3 } }, needs = { Backstab = "consume" },
		counts = { "display_hits_X_additional_times_while_dual_wielding" },
		-- Boss chịu được 3 lần Consume mỗi lần bị Engulfed (2 lần thêm với quái Unique), nên cứ 3 lần đánh thì một nhịp để gây lại.
		fed = { also = { { "Backstab" } }, wait = 1 / 3, uses = "engulf", needs = {} } },
	WolfCrossSlashPlayer = { seq = { { "Cross Slash", 1 } }, needs = { Shockwave = "marked" } },
}
