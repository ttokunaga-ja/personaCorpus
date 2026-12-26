# Vanessa Nguyen の仕事の事実

## 短文受付意図分類の研究計画

- 2024-04-15 14:00（サクラメント）、Vanessa Nguyen と Michael Serrano は受付意図12分類、初年度 macro-F1 目標0.82で合意した。用途への採用は Brandon Romero と別に検討する。
- 計画は `MDR-STI-20240416-RP-01-R01`（4月16日発行）。文書単位で学習・開発・評価区画を設計し、根拠のある正解が付き、12分類に支持件数がある固定評価区画で多数クラス基準と単語頻度の線形分類器を比較する。この時期の資料にモデルの実測 F1 はない。
- 12分類の英語名は New work request、Quote request、Schedule check、Reschedule、Cancel request、Job status、Send document、Request document、Correct record、Access issue、Report defect、Invoice question。

## 受付文書の取り込みと判定用の本文

- 5月2日に Vanessa と Joshua Ramirez が照合した4月末時点の文書集は Web form 2,160件、Shared inbox 1,440件、Service desk relay 1,200件、計4,800件。1件は受信した受付本文1通で、案件数・採点数とは別。
- 収録範囲を示す説明書は `MDR-STI-20240502-DD-01-R01`（5月2日発行）。5月7日に決めた判定用の抜粋は照合IDと受信本文だけで、件名、窓口名、routing tag、処理結果、担当者が後から付けた転送コメントを含めない。

## 5月の独立読解と6月の手順見直し

- 初版基準は `MDR-STI-20240513-GD-01-R01`（5月13日発行）。12分類の候補と本文の根拠を記録し、競合するときは裁定に回す。空欄と保留の区別や初回一致時の根拠再確認は、この版では未規定。
- 5月23日、Vanessa と Fatima Rahman が5月試行240件を確認。Web form は95一致・13不一致（108件）、Shared inbox は63・9（72件）、Service desk relay は49・11（60件）。合計207一致、33不一致。240件は4,800件の内数。
- 6月13日、Vanessa と Emily Chen が5月の不一致33件から18件を選び、最終文だけを読む規則を退けた。6月27日に全4,800件の独立再読を割り付け、5月の240件も新たに読み、候補が一致した場合も本文の根拠句を残すことにした。

## 7月18日の裁定と判定基準の改訂

- 7月18日14:00にサクラメントの研究会室で Vanessa と Fatima が独立再読を進めながら付け合わせてきた記録をもとに、残った境界例を照合して全件の処置を確定した。4,800件のうち、初回一致4,488件は正解候補4,456・保留32、初回不一致312件は正解候補218・保留94。
- 初回不一致の内訳（不一致／確定／保留）は日程70／54／16、取消56／42／14、文書送付・請求48／34／14、訂正46／32／14、進捗53／40／13、同格の二要求39／16／23。1件は代表となる境界1つにだけ数える。
- 4,800件の最終処置は正解ラベルが付いた評価区画への候補4,674件と、文面から意図を特定できず Hold とした126件。Hold は処置欄に記録し、正解ラベル欄は空のまま採点母集団から外す。初回読解の候補欄は読解履歴として保持する。
- 改訂基準は `MDR-STI-20240513-GD-01-R02`（7月18日発行）。12分類は同じで、一致でも本文の根拠を点検し、一つに定まらなければ Hold。Fatima が返した変更履歴付き控えは5月初版の発行情報を持つレビュー用の写し。
- 日程の対例は “Move the visit to Thursday”／“Thursday visit?”、取消は “Cancel the Friday visit”／“Can you do something about the Friday visit?”。文書の対例は “Could you send the invoice again?”／“Could you take care of the invoice again?”。各対の後者は要求された処理が不明のため Hold とする。

## 研究計画の回覧と改訂基準の引き渡し

- 1通目 “Short intake plan for Monday” は Michael Serrano → Vanessa Nguyen、4月10日10:18 PDT。2通目 “Re: Short intake plan for Monday” は Vanessa → Michael、4月16日11:02 PDT。1通目を引用し “Short intake intent research plan.pdf” を添付する。
- “July intake label guide for the handoff” は Vanessa → Fatima Rahman・Joshua Ramirez、7月19日10:12 PDT。“Short intake annotation guide July.docx” を添付し、保留126件を維持した状態で7月22日までの照合を頼む。
- Mercer 内部メールのアドレスは Vanessa `vanessa@mercer-document.example`、Michael `michael@mercer-document.example`、Fatima `fatima@mercer-document.example`、Joshua `joshua@mercer-document.example`。

## 1月の短文評価の取り下げ

- 2025-01-16 の研究会資料 `MDR-STI-20250116-LM-01-R01` のスライド3で、Vanessa は研究班に文書単位分割の単語頻度線形分類器 macro-F1 0.851（評価940文書、12分類）を示した。旧割付の学習／開発／評価は2,800／934／940文書。
- 1月23日に Nicole が同一案件の複数区画への割付を指摘した（方法レビュー `HEI-20250123-MR-01-R01`）。旧区画ペア別の重複なしの案件数／文書数は、学習・評価12／42、学習・開発7／24、開発・評価5／18。合計24案件・84文書で、3区画すべてにまたがった案件は0。
- Vanessa は1月23日から旧値の再利用を止めた。1月27日14:00に Vanessa・Michael・Fatima・Joshua が旧値の撤回、12分類と7月改訂の判定基準の維持を確認し、1月28日に Vanessa が研究会参加者へ撤回通知 `MDR-STI-20250128-RM-01-R01` を発行した。旧資料は履歴として保管。
- 1通目 “Short intake split question” は Nicole Foster（`nicole@hartwell-evaluation.example`）→ Vanessa Nguyen、1月23日09:26 PST。“Short intake partition review.pdf” を添付する。2通目 “Re: Short intake split question” は Vanessa → Nicole、同日10:08 PST。1通目を引用し、返信自体に添付はない。

## 案件単位の再割付と採点条件

- 2月の既知24案件での照合試行では、窓口内キーで一束に戻ったのは17案件（旧区画ペアの上記順に8／5／4）、窓口横断キーでは24案件（12／7／5）。Joshua が受領原記録または確認済み別名表で裏付けた窓口横断キーを使う。
- 再評価条件 `MDR-STI-20250212-RM-01-R01` は2月12日の初稿。Fatima の2月14日の変更履歴付き控えは初稿の番号・発行情報を保持し、3月12日の承認版で同一起番の `MDR-STI-20250212-RM-01-R02` に進めた。
- 4月3日に固定した案件単位割付は学習2,804、開発935、評価935文書。全3ペアで共有案件は0。旧・新とも割付対象は同じ正解付き4,674文書（1月の84文書を含む）で、旧来の Hold 126文書は割付と採点の範囲外。案件は割付の単位、受信本文1通は採点の単位。
- 4月の固定評価の分類別支持は、研究計画の分類順で132／90／110／85／55／98／70／65／52／58／67／53文書（計935）。学習区画の最頻分類は New work request で、多数クラス基準は935文書すべてをこの分類と予測する。
- 両比較は同じ固定評価区画・12分類・7月改訂基準を使う。単語頻度の線形分類器の入力は受信本文のみ。案件キー・経路情報を特徴に使わず、特徴や設定の選択は開発区画で完了する。macro-F1 は各分類の未丸めの 2TP/(2TP+FP+FN) を等重みで平均し、最後に報告桁へ丸める。

## 4月17日の再評価報告

- 4月の案件分割の線形分類器 macro-F1 は0.832、多数クラス基準は0.021（各935文書）。旧0.851は比較値として撤回済みであり、丸め値の差0.019は別の割付・別の評価集合をまたぐため、漏洩の効果量には使わない。
- “April intake rerun for our review” は Vanessa → Michael（Cc Fatima）、4月17日11:48 PDT。報告 `MDR-STI-20250417-RM-01-R01` の “Apr 17 - Case split reevaluation.pdf” と “Intake scores by split method.png” を添付する。14:00にこの3人で報告を確認し、0.832の引用に評価条件を付けると決めた。

## 5月の分割台帳の出所点検

- 5月23日14:00の週次研究会で Vanessa と Joshua は、次回比較への追加候補96文書（台帳96行）を点検した。4月固定評価の935文書とは別で、出所の直接確認68件と別名確認24件は候補のまま、出所不明4件は対象外。新しい比較の順位は保留し、4月の報告値はこの点検で再計算しない。
- 窓口別の直接確認／別名確認／出所不明は Web form 33／6／1、Shared inbox 19／11／2、Service desk relay 16／7／1（計40／32／24文書）。不明4件の理由は受領記録への参照欠落2件・別名対応の裏付け不足2件で、月末も対象外。

## 長文点検記録の対象確定と区画の固定

- 2025-07-28 14:00 PDT、Vanessa・Michael・Fatima・Joshua が対象を確認。Michael が長文点検記録2,400件・8分類の研究開始を承認し、短文課題と別の母数で管理する。開始提案は `MDR-LDI-20250725-RP-01-R01`、対象文書説明は `MDR-LDI-20250731-DD-01-R01`。
- 1通目 “Which inspection records count” は Vanessa → Michael、7月25日10:36 PDT。“Jul 28 - Inspection scope proposal.pdf” を添付。2通目 “Re: Which inspection records count” は Michael → Vanessa、7月28日15:16 PDT。1通目を引用し、返信側に新しい添付はない。アドレスは既出の `vanessa@mercer-document.example` と `michael@mercer-document.example`。
- 1記録は点検票1件。冒頭の状態、途中の所見、追記、最終処置、署名を含む本文を使い、台帳の系列キーと構造化正解ラベルは入力の外。正解は署名時に有効な処置を表す8分類のうち1つで、取り消された指示や過去の引用と区別する。
- 分類順は Repair required / Repeat inspection / Remove from service / Engineering review / Routine closeout / Monitor at next service / Record correction / No equipment finding。先頭4分類を要処置とする。判定手引きは `MDR-LDI-20250805-GD-01-R01`。
- Joshua と Fatima が8月7日に、同じ機器の原点検・再点検・訂正でつながる系列を分けず、学習1,440／開発480／評価480件で固定。区画間の共有系列は0で、固定後の窓の検討は開発区画で行う。
- 上記分類順の支持は、学習190／150／110／90／330／240／140／190、開発62／52／36／30／112／80／46／62、評価64／48／38／30／112／78／48／62。評価の要処置は180件。
- 本文長の帯を2,048以下／2,049〜2,560／2,561以上（トークン）とすると、学習402／278／760、開発133／94／253、評価136／92／252件。

## 点検記録の切詰め位置の読み合わせ

- 根拠対照メモの8月22日初稿は `MDR-LDI-20250822-RM-01-R01`。Fatima の8月26日の指摘入り控えは初稿の番号と発行情報を保持し、Vanessa の8月29日改訂版は `MDR-LDI-20250822-RM-01-R02`。改訂で窓の根拠残存と分類器の予測を別欄にした。
- 9月11日14:00 PDT の研究会は Vanessa・Fatima・Emily。板書は “First 2048” と “First 1536” + “Last 1024” の2本、下の帯の中段に空白を置き “Same budget?” と書いた。評価結果はこの時点で未取得。
- 10月の比較条件は冒頭2,048トークンと先頭1,536＋末尾1,024トークン。本文が各予算内なら順序どおり全体を1回だけ渡し、予算を超えた場合は各窓を重複なしで取り、両端条件では元の順に連結する。本文予算とは別の共通制御トークン、固定モデル、トークン化、評価区画、参照ラベルは同じ。

## 10月の見落とし比較と費用の確認

- 固定評価480件のうち、要処置4分類が正解の180件で、残り4分類を予測したときだけ見落としとする。冒頭のみ見落とし28件、両端のみ2件、両方9件、どちらも見落とさず141件。条件別の見落としは37件と11件。
- どちらかで見落とした39件について、全本文で有効な根拠句の末端を本文トークン位置の4帯（0〜25%、25%超〜50%、50%超〜75%、75%超〜100%）で集計。冒頭だけで見落とした28件は0／0／7／21、両端だけの2件は0／0／2／0、両方の9件は2／4／1／2で、帯計は2／4／10／23件。
- 両端で新たに見落とした2件は、修理指示自体が中段にある記録と、再点検の期限を決める条件節が中段にある記録。8月の開発例とは別の固定評価の記録。
- Brandon の費用比較 `MDR-LDI-20251013-AW-01-R01` は同じ480件を推論する各1回分、同じ機器・並列度・単価での相対指数。冒頭条件を100とし、アクセラレータ80→98、ホスト処理12→12、入力準備8→8で合計118（18%増）。
- 10月14日14:00 PDT、Vanessa と Brandon は37→11件、相対費用18%増を確認して用途採用を保留した。位置と予算を切り分けるため、各予算内で冒頭2,048対先頭1,536＋末尾512、冒頭2,560対先頭1,536＋末尾1,024を比べる。
- Emily は同一モデルで入力窓を点検、Fatima と Vanessa は逆方向の見落としも根拠位置別に読み、Brandon は同じ測定境界と単価で費用を取る。10月末時点で追加の2条件は未測定で、観測済みの2条件と合わせると比較は4条件。

## 短文の誤分類の読み合わせと考察の改稿

- 2026年1月12日14:00 PST、Vanessa Nguyen と Nicole Foster がサクラメントで160文書を読み合わせた。2025年4月の開発区画935文書について保存した線形分類器の開発時の予測から、正解と予測の組合せを見られるよう選んだ誤分類の部分集合。
- 根拠句と否定が掛かる箇所を、受信本文を読んでから正解・予測と突き合わせた。160件は固定評価935文書やその誤分類の件数、割合を表さず、既存ラベル・採点・特徴の変更はしない。
- 合議で否定の作用域に関わる41件は、動作の拒否18、属性の否定14、代わりの依頼9。明示された別の動作を求めるものを「代わりの依頼」、動作自体の拒否と日付など属性だけの拒否は別区分とし、1文書は1区分に数える。
- 合議後の上記3区分の、両者の当初の作用域フラグの一致／不一致は順に12／6、10／4、7／2（計29／12）。残る119件は102／17で、同じ原因とみなさず文面ごとの根拠を記録する。
- 考察の旧稿は `MDR-STI-20260108-RM-01-R01`（1月8日）、一括説明を撤回した改稿は同系列の `MDR-STI-20260108-RM-01-R02`（Issued 2月6日）。41件は読解上の観察で、モデル内部の原因を実証したものではない。
- 独立した連絡 “Reading the intake misses on Monday” は Vanessa → Nicole（Cc Fatima）、1月9日10:38 PST。Jan 12 - Intake error reading guide.pdf を添付。
- 独立した連絡 “Scope examples from Monday” は Vanessa → Nicole、1月15日11:12 PST。Negation scope counterexamples.pdf と Scope decisions by first read.tsv を添付。

## 編集者向け初稿の比較条件点検と送付日変更

- 初稿は `MDR-STI-20260420-RM-01-R01`（Issued 4月20日）。Emily Chen の4月23日のコメント付き控えは発行情報を保持し、6項目を本文に補った4月29日内部稿は `MDR-STI-20260420-RM-01-R02`。
- 4月23日14:00 PDTに Vanessa・Emily・Michael Serrano が点検し、欠けた比較条件を1シートで補うまで初稿の送付を3週間延ばすと決めた。当初4月24日、新しい受領予定5月15日。4月末は内部点検まで。
- 6項目の順は (1) 案件分割と非重複 (2) 共通の採点対象と参照ラベル (3) 受信本文のみの入力 (4) 開発区画だけでの特徴・設定選択 (5) 学習多数クラス基準 (6) 12分類の macro-F1 算定。値は既存の「案件単位の再割付と採点条件」「4月17日の再評価報告」に従う。
- 条件表は `MDR-STI-20260427-AW-01-R01`（Issued 4月27日）。Vanessa が根拠を照合して6行を埋め、Emily が4月30日までに改稿中の反映箇所を確認。固定評価の比較と開発誤分類の読解を分けた。
- 1通目 “Moving the short intake draft to May 15” は Vanessa → Eric Sandoval（`eric@ellis-technical.example`）、4月23日15:12 PDT。2通目 “Re: Moving the short intake draft to May 15” は Eric → Vanessa、4月24日09:34 PDT。1通目を引用して新日程を了承する。両方とも添付なし。
- 独立した連絡 “Six conditions to check in Methods” は Vanessa → Emily（`emily@mercer-document.example`、Cc Michael）、4月28日09:48 PDT。Short intake comparison conditions.xlsx を添付。

## 6月の低信頼度分類の保留閾値と読解

- 2026年6月の比較は正解付き受付本文800文書（Web form 360、Shared inbox 264、Service desk relay 176）。同じ文書ID、参照ラベル、保存済みの最上位予測・未丸め信頼度を使用し、保留適用前の誤分類は100件。2024年7月の正解なし Hold 126件は含めない。
- cutoff 未満を保留、同値を自動判定。0.450ちょうどは4件で 0.60→0.45 で保留から自動へ、0.600ちょうどは4件で両条件とも自動。0.60も0.45も予測ラベルは振分けによって変わらない。
- 0.60条件は保留144/800（18%）、誤分類捕捉22/100（22%）、自動判定656件（誤り78）。0.45条件は保留72/800（9%）、誤分類捕捉15/100（15%）、自動判定728件（誤り85）。捕捉率の分母100は両条件で共通。
- 0.60から0.45に下げると保留継続72件（誤り15・正解57）、新規自動72件（誤り7・正解65）、自動継続656件（誤り78・正解578）、新規保留0件。新規自動の経路別は Web form 31/誤り2、Shared inbox 24/誤り4、Service desk relay 17/誤り1。
- 6月8日14:00 PDTに研究会室で Vanessa と Emily が800件の比較条件を確認し、新規自動72件のうち誤り全7件と各経路から正解の対照1件ずつ（計10件）を読んだ。二人は受信本文の根拠を先に選び、その後に保存予測と参照ラベルを突合した。
- 戻る誤りは参照 Reschedule／予測 Schedule check が3件（CA-281・CA-342 は Shared inbox、CA-718 は Web form）、参照 Job status／予測 Cancel request が2件（CA-614 は Service desk relay、CA-547 は Shared inbox）、参照 Quote request／予測 New work request が2件（CA-390 は Web form、CA-433 は Shared inbox）。
- CA-281 は “Thursday instead” が変更依頼で月曜の確認は背景。CA-614 は以前の取消に触れた後の “Has the pump repair been signed off?” が現在の照会。CA-390 は “what a replacement seal would cost” が見積依頼で作業は未発注。
- 条件メモの初稿は `MDR-CA-20260603-RM-01-R01`（Issued June 3）。6月4日の Emily のコメント付き控えは初稿の発行情報を保持し、境界値の包含と捕捉の分母を指摘。確認後の改稿は同系列の `MDR-CA-20260603-RM-01-R02`（Issued June 9）。
- 1通目 “Monday - read what comes off hold” は Vanessa → Emily（`emily@mercer-document.example`）、6月5日10:22 PDT。Error capture metric definitions.pdf を添付。2通目 “Re: Monday - read what comes off hold” は Emily → Vanessa、同日11:08 PDT。1通目を引用し、添付なしで6月8日の読み方を確認する。

## 6月の用途判断と次回の確認条件

- 6月11日14:00 PDTに Vanessa、Michael Serrano、Emily、Brandon Romero が研究会。Michael は用途採用を保留し現行の振分けに変更を入れない。Emily は次回の比較条件、Brandon は誤振分けの復旧担当・計測点、Vanessa は独立した次回評価案を6月19日までに持ち寄る。
- 6月19日時点では、検知から正しい担当への受渡しまでを測る案を残した。正しい担当が受領した時刻の取得方法と許容する作業負担は未合意。次回の独立評価と復旧時間の計測はいずれも未実施。
- “June routing review - measures and movement” は Vanessa → Michael（`michael@mercer-document.example`）・Brandon（`brandon@mercer-document.example`）、Cc Emily、6月12日09:26 PDTの独立した連絡。Error capture metric definitions.pdf と Cutoff routing transitions.tsv を添付。

## M-14の7月評価集合と候補の選択

- 2026年7月の正解付き6,000受信本文を、受領記録と確認済み別名で裏付けた窓口横断案件キーで学習3,600／開発1,200／評価1,200文書に分けた。7月7日に Joshua が3組の共有案件各0、キー欠落0文書、重複採点ID 0件を確認した。
- Web form／Shared inbox／Service desk relay の順で学習1,642／1,125／833、開発534／382／284、評価515／401／284文書。過去の評価区画、2025年5月の候補、2026年6月の保留比較から持ち込まない。
- 参照は2024年7月改訂の12分類基準。既定の分類順で評価の支持は160／120／110／100／80／120／90／85／75／70／95／95（計1,200）。配分単位は案件、採点単位は本文1通。正解不明の旧 Hold 126件は含めず、信頼度で評価文書を取り除かない。
- 同じ7月の学習集合・正則化付き線形分類器で、R173 は単語頻度のみ、R184 は単語頻度と文字3〜5グラムを使う。受信本文以外の案件キー・経路・件名・後付けの追記を特徴に使わない。いずれも評価文書に上位1分類を出す。
- 7月8日、Vanessa と Emily は同じ開発1,200文書の macro-F1（R173 0.848、R184 0.871、文字2〜5グラム案 R187 0.870）を確認。R187を開発で止め、評価を見る前に R173 を比較用、R184 を固定候補として設定を閉じた。

## 7月16日のR184固定と採点結果

- 2026年7月16日13:30 PDTに Vanessa と Fatima が分割・同一参照・採点を照合し、14:20に固定。各分類は 2TP/(2TP+FP+FN)、12分類の未丸め値を等重みで平均する。
- 同じ評価1,200文書で R184 0.873、R173 0.852、差+0.021 macro-F1。未丸め平均は約0.872784697／0.852005305、差は約0.020779392。報告値と差はそれぞれ最後に小数第3位に丸める。
- R184が下がった分類は Reschedule、Send document、Correct record。Reschedule は支持100、R173 0.888（FN 9）、R184 0.829（FN 20）。FNの差11は両ラン間で入れ替わった文書数を表さない。
- 条件表は `MDR-STI-20260716-AW-01-R01`、固定報告は `MDR-STI-20260716-RM-01-R01`（ともに Issued July 16, 2026）。2025年4月の0.832と当時の多数クラス基準0.021はいずれも別の935文書の結果。

## R184の口頭発表資料と許可

- 発表資料は `MDR-STI-20260715-LM-01-R01`（Issued July 15）の結果先行案から、Emily の7月15日14:00 PDTの読み合わせを経て、同系列 `MDR-STI-20260715-LM-01-R02`（Issued July 16）で集合・比較条件を先にした。
- 1通目 “R184 figure and wording for the talk” は Vanessa → Michael、Cc Fatima、7月16日16:18 PDT。Jul 16 - R184 talk slides.pptx、R184 talk figure.png、Jul 16 - R184 fixed results.pdf、R184 run comparison.tsv を添付。PDF と TSV は社内の判断資料。
- 2通目 “Re: R184 figure and wording for the talk” は Michael → Vanessa、Cc Fatima、7月16日17:11 PDT。1通目を引用し、返信自体の添付なし。Michael が許可したのは Applied Document Research Forum の口頭発表での R02 と 0〜1軸の指定図、同じ1,200文書の評価条件・差・分類によるばらつきの説明。
- 本文例・固定報告・集計表の外部配布、会場外での再公開、用途採用・運用効果の主張は許可の範囲外。6月に保留した用途判断はこの評価で進めず、誤振分けの復旧時間は未計測。

## 7月21日の発表練習

- 7月21日14:00 PDTから研究会室で15分間、Vanessa・Michael・Fatima・Emily が通し練習。R02 と指定図を保持し、差の読み方を “a difference of 0.021 in macro-F1 on this evaluation” にそろえた。
- 前年値を尋ねられたときは別の評価集合と説明し、前年の数値は口頭発表に加えない。ノート付きの会場配布資料は作らない。

## 8月の長文点検記録の二度読み比較

- 2026年8月4日に比較条件を固定。2025年の学習・開発・評価と系列を共有しない評価4,000原記録を同じ参照ラベル・モデル・トークナイザー・制御トークンで採点し、入力は本文のみ。2025年10月の追加の同予算条件は今回の結果に含まれない。
- 冒頭のみは全記録に先頭最大2,048本文トークンを1回。二度読み案は同じ初回のあと、切詰め前の本文が3,200トークンを超える記録だけを先頭1,536＋末尾1,024で再推論し、2回目の予測で置き換える。3,200ちょうどは1回、再推論は評価で1,000／4,000件。
- 正解が要処置4分類で予測が非要処置なら見落とし、逆方向は誤警報。要処置の支持と見落とし数（冒頭のみ／二度読み案）は Repair required 350（11／7）、Repeat inspection 280（9／6）、Remove from service 210（7／6）、Engineering review 160（5／5）。
- 8月6日の要処置1,000件：冒頭のみ見落とし14、二度読み案のみ6、両方18、いずれもなし962。合計は32／1,000（3.2%）と24／1,000（2.4%）、低下0.8ポイント。救済／新規の分類別件数は上の順で6・4・2・2／2・1・1・2。
- 非要処置3,000件：誤警報は冒頭のみ90、二度読み案103（冒頭のみ4、二度読み案のみ17、両方86、なし2,893）。Fatima と Vanessa の翌日の再読では新規見落とし6件のうち、中段根拠の欠落4件、根拠が残っても旧処置を優先2件。

## 8月の原記録あたり計測と月額上限

- Brandon が8月3日に用途側の通常月100,000件、多い月120,000件、月額上限USD 4,500を確認。仕事量は受領した原記録数で、二度目の推論は追加費用に入れ、受領件数には足さない。上限は用途側の処理費に対するもの。
- Brandon の8月7日の計測は、採点集合とは別の同じ10,000原記録を両案で3反復、同一機器・並列度・測定境界。二度読み案は反復ごとに2,500件を再推論し、ホストとアクセラレータは両回の実使用時間を含む。
- 10,000原記録当たりの共通入力準備USD 40、ホストは平均30／40時間×USD 2、アクセラレータは平均16／24時間×USD 12.50（冒頭のみ／二度読み案）。1万件当たり全変動費USD 300／420。待機監視USD 600は変動費と別に月1回だけ加える。
- 8月7日初版 `MDR-LDI-20260807-AW-01-R01` は別用途80,000件と昼間の仮枠60,000件を混在させ、USD 3,000／3,120とした。8月10日に指摘し、8月11日発行の同系列 `MDR-LDI-20260807-AW-01-R02` では両案に同じ月間処理量を適用する。
- 同じ月間80,000／100,000／120,000原記録で冒頭のみUSD 3,000／3,600／4,200、二度読み案USD 3,960／4,800／5,640。通常月の増分USD 1,200はアクセラレータ1,000・ホスト200。アクセラレータ費だけ置き換えた月額4,600でも上限を100超える。
- 費用曲線は二度読み率25%と固定費600を保持して月の量で比例換算し、二度読み案は約92,857原記録で上限に達する。8月18日の別の感度計算は月100,000件固定で二度読み率を動かし、増分の比例を仮定すると18.75%で4,500。18.75%での費用も精度も未測定。

## 8月11日の用途保留と後続の確認

- 2026年8月11日14:00 PDT、Vanessa Nguyen と Brandon Romero が同じ月100,000原記録で費目を再計算し、二度読み案は上限をUSD 300超過と確認。研究結果は保持し、用途採用は保留して現行の担当者確認を続ける。判断文書は8月12日発行 `MDR-LDI-20260812-RM-01-R01`。
- 独立した事前連絡 “For two - August inspection costs” は8月11日13:06 PDT、Vanessa → Brandon。“Can the second read fit in August.pptx” を添付。
- 1通目 “Inspection routing stays on hold” は8月12日11:18 PDT、Vanessa → Michael、Cc Brandon。“Aug 11 - Inspection use decision.pdf” と “Aug 11 - Matched-volume costs.xlsx” を添付。
- 2通目 “Re: Inspection routing stays on hold” は8月13日09:42 PDT、Michael → Vanessa、Cc Brandon。本文の引用・添付はなし。両通の Message-ID は順に `<b38e1b4d-f8c4-41dc-9ee4-840cf70d5327@mercer-document.example>` と `<8bfd5d87-d24d-4a6d-9dda-12e2d7cec825@mercer-document.example>`。2通目の In-Reply-To と References に1通目のIDを入れる。
- Brandon はピーク時の到着と費用の計測、Vanessa は遅延・誤振分け時の人への引き継ぎを8月25日までに論点化する。8月21日の指摘で初回予測を自動で返す案を外し、確認担当への引き継ぎは未実装の計測案に留める。
- 8月25日14:00 PDT、Vanessa、Michael、Brandon、Emily、Fatima が保留を維持。Brandon は時間帯別の到着・処理時間、Emily と Fatima は別系列での見落とし・誤警報、Vanessa は確認担当と復旧工数を追う。応答時間と許容負担の基準、再審議日は未設定。

## 編集者への短文受付論文の改訂稿返送

- Eric Sandoval は4月29日付の編集用 R02（`MDR-STI-20260420-RM-01-R02`）を9月8日に Word コメント2件（図だけで数値を確認できるか、要旨で160件が採点対象に見えないか）付きで返し、17日までに改訂稿と別紙回答を求めた。本文・発行情報は維持。元著者 Vanessa、最終更新者 Eric。
- Nicole Foster の指摘PDFは `HEI-20260909-MR-01-R01`（Issued September 9, 2026）。指摘 N1〜N9 の通し番号は PDF・回答書・箇所照合表で共通。9月14日14:00 PDT に Vanessa、Michael Serrano、Fatima Rahman が反映7件・対象外2件と送付範囲を決めた。
- N1 は R02 Methods / Partitions and reference → R03 Case Allocation。案件は割付単位で、学習2,804／開発935／評価935文書、区画3組の共有案件は各0。
- N2 は同じ R02 小節 → R03 Scoring Set。受信本文1通を採点単位とし、Hold 126文書は割付・採点外。両手法は同じ評価935文書・12分類の参照ラベルで採点。
- N3 は R02 Methods / Comparison and scoring → R03 Comparator。学習区画の最多分類 New work request を基準が全評価文書に予測することを明示する。
- N4 は同じ R02 小節 → R03 Macro-F1。各分類の未丸め F1 を等重みで平均して最後に丸める順を明示する。
- N5 は R02 Results の比較段落 → R03 Results / Figure 1。0〜1の共通軸・12分類 macro-F1、学習多数クラス基準0.021／単語頻度の線形分類器0.832、同じ評価935文書。注釈入り PNG はこの図の軸起点・値ラベル・母数を指し、掲載図は注釈なし。
- N6 は R02 Abstract と Methods / Reading selected errors → R03 Abstract と Methods / Diagnostic Reading。開発区画の保存済み予測から選んだ誤分類160件を診断に用いたことを先に示す。
- N7 は R02 Discussion → R03 Scope Examples。41件（18／14／9）は否定の作用域の読解上の観察で、残り119件や分類器の予測原因へ一般化しない。
- N8（R02 Results の比較段落 → R03 Figure 1）は対象外。7月 R184 は別評価1,200文書・別比較対象で、4月の比較図に追加すると同一集合の差と読める。N9（R02 Partitions and reference → R03 Case Allocation）は対象外。窓口横断キーの対応表は内部資料として保持し、文書には共有案件数の集計を示す。
- 送付用改訂稿は `MDR-STI-20260420-RM-01-R03`、回答書は `MDR-STI-20260917-RM-01-R01`、9件の箇所照合表は `MDR-STI-20260917-AW-01-R01`（いずれも Issued September 17, 2026）。ローカルの改訂稿PDFは同じ R03 の Word 出力。
- 独立した受領メール “Short intake copy back from Ellis” は9月8日09:21 PDT、Eric → Vanessa。“Short intake paper - Eric's comments.docx” を添付。
- 独立した受領メール “Nine final points on short intake” は9月9日10:18 PDT、Nicole → Vanessa。“Short intake final methods comments.pdf” を添付。
- 1通目 “Short intake revision for Ellis” は9月17日11:26 PDT、Vanessa → Eric。“Sep 17 - Short intake paper R03.docx”、“Response to the final methods comments.docx”、“Locations of the September edits.xlsx” を添付。ページ確認用PDFと注釈画像は手元用。
- 2通目 “Re: Short intake revision for Ellis” は9月18日09:46 PDT、Eric → Vanessa。3添付の受領と編集工程への引き渡しを知らせる。本文の引用なし、新規添付なし、採否は未定。
- 改訂稿返送2通の Message-ID は順に `<b2e78d44-5287-4802-9e49-b311fb296fc3@mercer-document.example>`、`<6fabe157-f37d-4244-80f5-dd27a01b17b5@ellis-technical.example>`。返信の In-Reply-To・References は1通目のID。

## 点検記録論文と購買記録論文の査読打診

- 2026年9月21日14:00 PDT、Vanessa と Michael が二つの打診を確認。点検記録の共著者 Scott Marquez（Dawson Industrial Documents Inc）とは2025年11月に共同研究費申請を準備した関係があり辞退する。申請準備は採択・受給を意味しない。
- Fenwick Public Records Lab の購買記録論文は Nicole の示した著者・所属について、共著・共同作業・資金関係の重なりが確認されず、Vanessa が引き受ける。可否の返事は2件とも9月23日まで、引受分の査読期限は10月12日。
- 点検記録の件名は “Review request - inspection follow-up records”、論文名は “Finding follow-up actions in inspection records”。1通目は Nicole → Vanessa、9月21日09:07 PDT。2通目は同件名に “Re: ” を付けた Vanessa → Nicole、9月22日09:22 PDT の辞退。
- 点検記録の Message-ID は順に `<1981d797-66e8-4c0c-9a01-eace80fa4bb2@hartwell-evaluation.example>`、`<f16c7ea6-94b5-438d-93ee-75f078793fc8@mercer-document.example>`。2通目は1通目を引用し In-Reply-To・References に1通目のIDを使う。両通とも添付なし。
- 購買記録の件名は “Review request - purchase record line grouping”、論文名は “Line grouping in municipal purchase records”。1通目は Nicole → Vanessa、9月21日10:12 PDT。2通目は同件名に “Re: ” を付けた Vanessa → Nicole、9月22日10:08 PDT の受諾。
- 購買記録の Message-ID は順に `<783ceba6-96da-4a0c-a2f3-d54bf1765d95@hartwell-evaluation.example>`、`<c972656e-022e-4dda-9d36-e8c3576a2cf5@mercer-document.example>`。2通目は1通目を引用し In-Reply-To・References に1通目のIDを使う。両通とも添付なし。
- 担当登録の独立した連絡 “October 12 review assignment confirmed” は9月23日09:36 PDT、Nicole → Vanessa。Fenwick の締切は10月12日、論文へのアクセスは後続の個別案内。添付なし。

## 8月9日の保留判定の再生試行（2024年）

- 8月6日に Joshua と Fatima は7月の正解付き4,674文書を文書単位で学習2,800／開発934／評価940に割り付けた。8月の試行は開発から固定した800本文（Web form 360／Shared inbox 264／Service desk relay 176）。7月の正解なし Hold 126件は全区画の外。
- 保存済み最上位予測と未丸め信頼度で、0.60未満を確認待ち、同値以上を自動側とする単一条件を再生した。予測ラベルと正解は固定し、実際の受付への振分けは行わない。
- 確認待ちは正解122＋誤り22＝144、自動側は正解578＋誤り78＝656。誤分類捕捉率22/100＝22%、確認待ち率144/800＝18%。捕捉は分類の訂正を意味しない。
- 確認待ちの正解／誤りは Web form 49／10、Shared inbox 49／9、Service desk relay 24／3。各入口の確認待ち合計は59／58／27。
- 8月9日14:00 PDTに Vanessa と Emily Chen は各セルから1例ずつ計4例を持ち寄り、先に本文の動作を読み、保存予測と参照ラベルを突き合わせた。Vanessa は 8月14日に Michael と Brandon に144件の負担を伝え、現行の受付を維持し閾値を再検討する。
- 1通目 “Friday - check the replay queue” は Vanessa → Emily、2024-08-08 09:38 PDT。August routing replay conditions.pdf を添付。2通目 “Re: Friday - check the replay queue” は Emily → Vanessa、同日10:51 PDT。1通目を引用し、添付なし。

## 9月の短文大型案の開発比較と同量の計時（2024年）

- 9月12日に Vanessa、Fatima、Emily が比較条件を確認。線形（単語頻度）と大型（文脈モデル）は同じ学習2,800本文・開発934本文・7月改訂の12分類で比較し、入力は本文のみ。開発934件には8月の試行800件を含むが、9月は保留を適用せず全件を採点し、評価940件は開けない。
- 9月30日の開発結果は線形0.827／大型0.846（12分類の未丸め F1 の等重み平均を3桁に丸めた値）。Cancel request は支持57、線形0.877／大型0.832、FN は7／10。初年度目標0.82と用途判断は区別する。
- 計時は同じ常駐ワーカーで開発本文934件＋先頭66件の再送を各回同順で直列に流し、モデルごとに3回。全経路は最初のパースから最後の宛先出力まで。起動、外部待機、人手確認は範囲外。再送66件を F1 には加えない。
- 10月1日に Emily が残した全経路秒は線形98／100／103、大型206／210／214（中央値100／210）。大型の推論部だけなら149／150／153秒（中央値150）。推論部と全経路の混在で出た1.50倍は作業値。

## 10月8日の用途判断と比較資料の整理（2024年）

- 10月8日午前に Vanessa と Brandon Romero が全経路を共通の端点に揃えた。ワーカー配賦単価は両案 USD 1.20/時。各回1,000受付から10,000受付に換算して線形 USD 0.3333、大型 USD 0.7000（表示4桁）、丸め前の単位費用の比は2.10。
- 10月3日の作業稿 `MDR-STI-20241003-LM-01-R01` の費用比較を、10月8日発行の `MDR-STI-20241003-LM-01-R02` で1.50倍から2.10倍へ差し替えた。開発結果の表は同じ。
- 10月8日14:00 PDTに Vanessa、Michael Serrano、Brandon、Emily が研究会。Michael は大型案を自動受付用途に不採用とし、Vanessa が研究用の比較結果と確定試算、Emily が計時表を残す。8月試行の閾値はこの場で決めない。
- “October intake decision and timing sheet” は Vanessa → Michael・Brandon（Cc Emily）、2024-10-09 10:47 PDTの独立した連絡。Larger model decision memo.pdf と Intake cost at equal volume.xlsx の2本を添付する。

## 11月の短文受付返信と引用除去の試行（2024年）

- 11月6日の小研究会で Vanessa Nguyen と Emily Chen が文書単位の開発934通を照合ID順に確認し、受信本文に返信部と以前の文面がある120通を照合IDごとに一度選んだ。件名・経路・後付けの転送コメントは根拠にせず、評価940通は開かない。
- 境界明瞭86通は行頭引用符62・独立した帰属行24、不明瞭34通は折り返し混じりの帰属語22・文脈のみ12。1通1区分とし、行頭引用符と独立した帰属行が併存するときは前者に取る。
- 11月12〜13日に原文と最初の引用候補行から末尾を落とした抜粋を対で読んだ。不明瞭群も推定開始行を置き、途中に戻る現行文は復元しない。既存の正解と予測は開かず、読める現在の動作と対象を比べた。
- 変化の区分は同じ読解／日程変更の変更元の日付だけ特定不能（変更動作と希望日は残る）／別の動作として読める／動作が特定不能。明瞭は70／9／4／3、不明瞭は21／3／5／5。総計91／12／9／8で1通1区分。
- 変更元の日付を落とした12通の手掛かり内訳は、行頭引用符7・独立した帰属行2・折り返し混じりの帰属語2・文脈のみ1。変更元・返信で希望した日・抜粋に残る日を照合表で別欄に置く。
- Q27は明瞭（行頭引用符）。返信 “Could we move that one to Apr 26?” の “that one” が引用中の Apr 23 の予約枠を指す。抜粋にも希望日の Apr 26 は残り、変更元の Apr 23 は消える。
- Q91は不明瞭（折り返し混じりの帰属語）。現在部の “Ignore my cancellation below.” の後に古い取消し文が挟まり、その後に現在の領収書依頼がある。抜粋には冒頭の撤回文だけが残り、動作が特定不能になる。Q54は明瞭で引用除去後も現在部の Apr 29 の予約取消しが読める。
- 11月14日の対照読解PDFは `MDR-STI-20241114-RM-01-R01`、変更元の日付の照合表は `MDR-STI-20241114-AW-01-R01`。11月18日14:00 PST に Vanessa と Fatima Rahman が原文・抜粋を読み比べ、変更元の日付を落とした12通を確認した。
- 1通目 “Reply excerpts for Monday” は Vanessa → Fatima、2024-11-14 14:23 PST。“Intake reply paired readings.pdf” と “Reschedule date check.xlsx” を添付。2通目 “Re: Reply excerpts for Monday” は Fatima → Vanessa、2024-11-15 10:03 PST。1通目の本文を引用し、新規添付なし。
- 11月21日14:00 PST の研究会は Vanessa、Emily、Fatima、Michael Serrano が出席。一律除去を採用せず原文を保持し、後続の比較には境界群と群の件数、動作の変化、変更元の日付の欠落を区別して残すと決めた。正解の改訂や採点は行わない。
- 決定メモの11月19日初稿は `MDR-STI-20241119-RM-01-R01`。同日の Emily コメント付き控えは初稿の番号・発行欄を保持。11月22日発行の Word と配布PDFは同じ版 `MDR-STI-20241119-RM-01-R02`。
- 独立した連絡 “November intake reply decision” は Vanessa → Michael・Emily（Cc Fatima）、2024-11-25 10:21 PST。“Quote strip decision memo.pdf” と “Reply reading changes.csv” を添付。Emily の社内メールは `emily@mercer-document.example`。

## 12月の模擬受付と再生順の照合（2024年）

- 模擬時計は12月4日（水）〜6日（金）の PST、各日09:00〜17:00に200通、計600通。所与の確認対象は28／32／30通（計90通）。8月の開発800本文とは別の研究室内の列で、受信本文・正解・予測・実利用記録を持たない。
- 対象の時刻は各日とも午前09:15＋18j分、昼12:05＋3j＋（jを3で割った余り）分、午後14:15＋12j分。各区間で j は0から始め、件数は4日8／10／10、5日7／18／7、6日8／14／8。
- 対象外は各日200通との差を09:02＋2j＋⌊j/3⌋分（j は日ごとに0から）で埋める。日付・到着時刻の昇順で同分は対象を先にし、到着順1〜600に QD-001〜QD-600 を振る。
- 12月9日午前に Vanessa Nguyen と Brandon Romero が、対象を先頭に寄せた誤ソートで先頭が QD-001（4日09:02）から QD-007（4日09:15）に変わるのを発見。固定表へ戻し、600通の順番・キー・時刻・確認要否を照合した。QD-024（対象）と QD-025（対象外）は4日09:51。
- 準備連絡の1通目 “December intake replay setup” は12月3日14:06 PST、Vanessa → Brandon（Cc Emily Chen）。Review timing definitions.pdf と Three-day replay design.pdf を添付。
- 2通目 “Re: December intake replay setup” は12月10日13:07 PST、Emily → Vanessa・Brandon。1通目を引用し、Review staffing - Emily comments.docx と Review arrivals by shift window.csv を添付する。
- 定義書 Review timing definitions.pdf は `MDR-CA-20241203-RM-01-R01`。同日発行の再生設計書がこの定義書を参照し、11日の勤務条件表も同じ定義を使う。
- 12月3日の準備連絡の Message-ID は `<a1251371-463e-4091-83d2-bec571d27af1@mercer-document.example>`。10日の返信はこの ID を In-Reply-To と References に使う。
- Mercer の社内宛先は Emily が `emily@mercer-document.example`、Brandon が `brandon@mercer-document.example`、Michael が `michael@mercer-document.example`。

## 12月の休憩込みの確認待ちと人員判断（2024年）

- 両条件とも日初は空、確認担当1人・先着順・着手から完了まで3分固定。初案は09:00〜17:00連続、修正条件では12:00〜13:00だけ確認を止め、受信は続く。今回は12:00をまたぐ作業はなく、勤務時間の理論枠は休憩なし160／あり140通。
- 着手は到着と直前の完了の遅い方。休憩ありでその時刻が12:00以上13:00未満なら13:00へ送る。待ち＝着手−到着、完了まで＝完了−到着。未処理は到着済み・完了前（確認中を含む）、同時刻は完了を除いて到着を数える。
- Vanessa の人員メモ初稿は `MDR-CA-20241206-RM-01-R01`（Issued December 6）。10日午前の Emily のコメント控えは発行情報を保持。Vanessa は13日に同系列 `MDR-CA-20241206-RM-01-R02` を発行し、平均30通・90分だけで1人で足りるとする記述を取り下げた。
- 日別必要工数は84／96／90分。休憩なしの待ち0／1／2分の件数は4日23／2／3、5日22／5／5、6日22／4／4で、未処理の最大は毎日2通。休憩ありの昼外48通は待ち0分、昼42通の待ち53／54／55分は13／14／15通。両条件とも日末残0。
- 休憩ありの13:00未処理は4日10／5日18／6日14。13:15は5／13／9、13:30は0／8／4。昼分の最終完了は13:30／13:54／13:42。5日の最大18は12:58に達し、13:03の最初の完了で17になる。
- 5日の昼の初回 QD-287 は12:05到着、13:00着手、13:03完了。最後の QD-327 は12:58到着、13:51着手、13:54完了。13:00直後は17通が未着手で1通が確認中。全3日の最長は着手まで55分、完了まで58分。
- 12月18日14:00 PST に Vanessa、Michael Serrano、Brandon、Emily が研究会。日平均だけで配置を決める案を取り下げ、現行の受付と担当割を維持。Vanessa は翌日回覧、Brandon は代行の責任分担と許容待ち、Emily は別の到着形状の論点を後続の検討に残す。
- 18日の会合では Brandon の説明資料 `MDR-CA-20241216-LM-01-R01` を参照。会合の記録 `MDR-CA-20241218-LR-01-R01` は19日の回覧用所見の決定根拠。
- 独立した回覧 “December review queue findings” は12月19日10:27 PST、Vanessa → Michael・Brandon（Cc Emily）。December review workload findings.pdf と Review arrivals and completions.csv を添付。

## フォーラムの短文受付意図分類の要旨（2025年2月）

- Applied Document Research Forum の Methods Abstracts は2月14日17:00 PST締切。題名・著者・所属は別欄。Abstract 欄は引用例を含め本文500語までのプレーンテキストで、図・表・脚注・添付を受け付けない。実施前の比較は計画として説明できる。
- “February methods abstract call” は Charlotte Pearson（`charlotte@adr-forum.example`）→ Vanessa、2月3日09:24 PST の独立した連絡。“ADRF Abstract Submission Guide.pdf” を添付する。
- 照会の1通目 “Plain text in the methods abstract” は Vanessa → Charlotte、2月4日10:12 PST。2通目 “Re: Plain text in the methods abstract” は Charlotte → Vanessa、2月5日09:38 PST。2通目は1通目を引用し、どちらも添付なし。
- “Methods abstract for Wednesday” は Vanessa → Michael、2月10日16:04 PST の独立した連絡。“Short intake abstract - Draft.docx” を添付し、12日14:00の読み合わせを頼む。
- 題は “Reference Labels for Short Intake Text”、著者 Vanessa Nguyen、所属 Mercer Document Research Inc。2月10日の620語初稿と2月12日の Michael コメント控えは `MDR-STI-20250210-RM-01-R01`（Issued February 10）。2月14日の492語の Word と PDF は同じ `MDR-STI-20250210-RM-01-R02`（Issued February 14）。
- 2月12日14:00 PST の読み合わせは Vanessa、Michael Serrano、Fatima Rahman。Michael は応用見込み140語の削除を指示し、保留の根拠と比較条件を残した。外部要旨の対例は7月改訂基準の日程の対で、取消し・請求書の対は内部の検討に留める。
- 要旨が述べる比較は、案件単位の割付を採点前に固定し、本文1通を採点単位として、学習区画の多数クラス基準と単語頻度線形分類器を同じ評価文書で比べる計画。新しい評価区画の件数やスコアは2月の要旨にはない。
- Vanessa は2月14日14:26 PST に140語の応用段落を削って他の説明を詰めた492語の本文をフォームで送信し、受付番号 `ADRF-274` を得た。14:33の提出控え PDF は Word の R02 をそのまま書き出した手元控えで、受付番号は提出ログに記す。

## 3月の信頼度帯比較の抽出と採点（2025年）

- March confidence sampling design.pdf は `MDR-CA-20250305-RP-01-R01`（3月5日発行）。3月7日に Joshua は新規の研究室内受付から、参照が確定したものを窓口内で無作為・非復元に各200通抽出した。Web form／Shared inbox／Service desk relay の順に候補214／216／211、参照未確定で除外4／6／3、適格未抽出10／10／8。
- 新規の600通は1案件1通で、既存の短文コレクション・4月の固定評価・12月の到着再生とは独立。参照は既存の12分類の定義に従う。3月10日に Emily が同一の研究用分類器で本文だけを採点し、元精度の最上位スコアと予測を保存後、照合IDで窓口と参照を結合した。窓口・照合ID・参照は分類器の入力に含めない。
- 帯は元精度で [0, 0.60)、[0.60, 0.75)、[0.75, 0.90)、[0.90, 1.00]。境界の同値は上の帯、1.00も最上位帯に含む。正答は固定した最上位予測と参照の一致で数え、帯は集計用で振り分けには使わない。
- “March confidence draw for review” は2025年3月5日14:19 PST、Vanessa → Emily Chen・Joshua Ramirez の独立連絡。March confidence sampling design.pdf を添付する。

## 3月の表示丸めの訂正と窓口別の支持（2025年）

- 以下の窓口順は Web form／Shared inbox／Service desk relay、値は支持/正答。元精度では [0, 0.60) が18/8・28/12・42/16、[0.60, 0.75) が36/23・48/29・62/35。
- [0.75, 0.90) は58/45・60/44・68/46、[0.90, 1.00] は88/84・64/56・28/20。帯別支持は88・146・186・180、帯別正答は36・87・135・160、全体418正答/600通。
- 3月11日の旧CSVは表示用に2桁へ四捨五入した列で帯を決めていた。丸めで上の帯へ移った通数/正答は、0.60境界で1/1・1/0・2/1、0.75で1/1・2/1・2/1、0.90で2/2・3/2・2/1。移動は計16通、下方移動は0通。
- 3月12日に Emily と Vanessa は、元精度0.897が表示0.90になり、元精度0.900と表示で区別できないことを確認した。旧版の最上位は86/90・58/67・21/30（正答/支持）、計165/187。14日の訂正票 `MDR-CA-20250314-RM-01-R01` と元精度CSVで最上位を160/180に直し、同じ600通・418正答・予測・参照を維持した。
- 3月19日に Emily と Vanessa が読んだ最上位帯の Service desk relay の誤り2通は、MC-S146（0.943、参照 Schedule check／予測 Reschedule）と MC-S187（0.966、参照 Job status／予測 New work request）。両通とも丸めでの帯移動はない。

## 3月の帯内の重みの協議と回覧（2025年）

- 帯内プール率は正答合計÷帯内支持合計、窓口等重み平均は各窓口の正答率を1/3ずつで平均する。最上位は前者が160/180＝88.89%、後者が84/88・56/64・20/28の平均＝84.79%。プール率が高い差は元精度の比から4.09百分率ポイント。表示丸めはそれぞれ最後に行う。
- 比較メモ初稿は `MDR-CA-20250314-RM-02-R01`（Issued March 14）。Fatima は3月17日10:33 PDTの赤字と10:37 PDTのコメントで、運用への外挿の削除と4帯の正答数・支持の併記を求めた。赤字控えは初稿の番号と発行日を保持し、配布版PDFは同系列の `MDR-CA-20250314-RM-02-R02`（Issued March 24）。
- 3月20日14:00 PDTの内部研究会は Vanessa、Emily、Fatima、Michael Serrano、Brandon Romero。4帯の窓口別支持・正答数と二つの帯内集約を示し、均等抽出から実運用の正答率を推定せず、閾値も選ばないと決めた。Vanessa は24日に配布版を用意し、Brandon は運用で別途要る記録の論点を持ち帰った。
- “March confidence findings and counts” は2025年3月25日10:14 PDT、Vanessa → Michael・Emily・Fatima・Brandon の独立連絡。March confidence band findings.pdf と March confidence band results.csv を添付する。

## 6月の短文受付候補の受信順の復元（2025年）

- 6月2〜6日に Vanessa Nguyen と Joshua Ramirez は5月末時点の92通（Direct 68／Alias 24）だけを照合。WF-040・SI-031・SI-032・SD-024は対象外のままで、出所区分・文書ID・証跡参照は5月の照合表から引き継ぐ。
- 案件リンクは受領原記録と確認済み別名で確かめ、案件内の順は受領原記録の時刻で決める。分までしか表示されない控えで同じ分に見えた場合も、原記録の秒を使う。以下の時刻は PDT。
- 58案件（INT-201〜INT-258）の長さ1／2／3／4通は36／13／6／3案件。初信58通と追伸34通で計92通。複数通は22案件、受信位置2／3／4の通数は22／9／3。
- INT-214は5月9日、WF-014（08:42:16、訪問を依頼）→ SI-021（09:06:31、電話は14:00以降に限定）→ SD-009（09:24:10、訪問依頼と電話可能時刻を再送）→ SI-029（11:18:45、到着前に電話する条件を追加）。追伸の区分は Added condition／Resend／Added condition。
- INT-237は5月13日、SD-017（09:48:22、点検報告書の送付を依頼）→ SI-006（10:03:12、請求窓口を写しの宛先に追加）→ SI-025（10:03:46、追加後の依頼を再送）。控えでは後二通がともに10:03と表示されるため、SI-R006／SI-R025の原記録の秒で解消した。追伸の区分は Added condition／Resend。
- INT-251は5月20日、WF-034（08:56:14、火曜午前と木曜午後の二つの予約枠を明記）→ SD-012（09:41:08、“Please move that one to Friday”）。移す対象を確定できず追伸は Unresolved。
- 照会の1通目 “June intake receipt order” は Vanessa → Joshua、6月2日10:18、回答希望は6月6日。2通目 “Re: June intake receipt order” は Joshua → Vanessa、6月3日09:37。第1通を引用し、両通とも添付なし。

## 6月の追伸の読解と研究用見本の判断（2025年）

- 独立した依頼 “Reading the June intake follow-ups” は Vanessa → Fatima、6月9日15:04 PDT。Follow-up reading instructions.pdf と June receipt order check.xlsx の2本を添付し、6月12日の読み合わせを依頼。
- 6月12日14:00 PDTに Vanessa と Fatima Rahman が34通を照合。Added condition は初信にない条件を本文から特定できるもの、Resend はその時点で有効な要求と条件を繰り返したもの、Unresolved は対象等が特定できず決着しなかったもの。既存の正解と予測は開かない。
- 受信位置2／3／4の Added condition・Resend・Unresolved は順に10／9／3、4／2／3、2／1／0。全体16／12／6通。追加条件16通は12案件に属し、うち4案件で2通ずつ追加があった。
- Vanessa の6月16日の初信抽出案と、その日の Fatima コメント付き控えは同じ MDR-STI-20250616-RM-01-R01（Issued June 16）。追伸を欄外に置く案は採用しなかった。
- 6月24日14:00 PDTに Vanessa、Michael Serrano、Fatima、Joshua、Emily Chen が研究会。Michael は初信のみの抽出を見送り、案件ごとに受信順の本文を残して読む内部研究用見本に限定した。モデルの順位付け・採点・既存区画への追加は行わない。
- Joshua が出所と順序の照合表を保管し、Fatima は未確定の根拠を保留のまま残す。Vanessa が6月26日に扱いの説明書を発行し、27日に研究班へ回す。4月の固定評価935文書と7月の長文点検記録は別に扱う。
- 独立した回覧 “June intake sequence notes and counts” は Vanessa → Michael・Fatima・Joshua・Emily、6月27日10:22 PDT。Handling intake follow-ups.pdf と June intake case lengths.csv の2本を添付。

## 9月のChloeの点検記録練習（2025年）

- 8月11日の指導記録 `MDR-LDI-20250811-RM-01-R01` は、長文開発区画の既知の誤分類40件で Chloe の根拠説明が30件一致し、単独判定を1か月延期した記録。9月は処置と根拠を別々に照合する。
- 9月4日に Vanessa Nguyen と Joshua Ramirez が8月7日固定の長文開発480件から32件を確保。前月40件と記録系列の重なりはなく、固定評価は使わない。Vanessa の配布冊子 `MDR-LDI-20250908-RM-01-R01` では Q01〜Q32 とし、参照処置と根拠は別に管理。
- 9月11日9:15〜11:15 PDTに Vanessa と Chloe Pearson が全32件の初回読解を照合前に記入、13:00〜13:35に読み合わせ。署名時点の有効な処置を8分類で、根拠を有効な原文の文言と所在で判定し、結果には読み合わせ前の記入を使う。
- 初回の内訳は、両方一致27件、処置のみ一致1件（Q14）、根拠のみ一致1件（Q25）、両方不一致3件（Q07・Q19・Q28）。最後の3件は後段の取消しを見落とした。これは2人の練習の一致で、モデルの採点には使わない。
- Q07 は冒頭の “Remove from service pending review.” を Chloe が初回に選んだ。後段の “Withdraw the removal order. Repeat inspection before the next shift.” が署名時に有効で、再読で Chloe は Repeat inspection に訂正。別紙の鉛筆記入に両方残る。
- Q08 は中段の “Monitor the seal at the next service.” が有効で、末尾は定型署名のみ。Chloe は初回から文言・所在と Monitor at next service が一致し、再読で署名のみと書き添えた。この記録は Q07 と同じ別紙に載る。
- Q19 は旧 Repair required が後段で取り消され、署名時は台帳の機器番号だけを直す Record correction。Q28 は旧 Repeat inspection が取り消され Engineering review に変更。両件で Chloe の初回の処置・根拠は旧指示を指していた。
- Q14 は Routine closeout で一致したが、Chloe は “Close the inspection as routine.” を有効な指示欄でなく旧指示の引用欄から採った。Q25 は “Repeat inspection before restart.” の所在と引用は一致したが、Chloe は Monitor at next service と分類した。
- 連絡1通目 “Thursday inspection practice” は9月9日10:21 PDT、Vanessa → Chloe、`Inspection reading practice.pdf` を添付。2通目 “Re: Thursday inspection practice” は同日13:08、Chloe → Vanessa、1通目を引用、新規添付なし。アドレスは `vanessa@mercer-document.example` と `chloe@mercer-document.example`。

## 9月のChloeの指導面談と根拠の引渡し（2025年）

- 9月16日13:00 PDTに Vanessa と Chloe が再指導と面談。Q19 の取消しと Q08 の定型署名を対にして読んだ。Vanessa の面談初稿 `MDR-LDI-20250916-LR-01-R01` は “independent reading” と書き、9月17日の Michael Serrano のコメント入り控えも同じ番号・発行日を保持する。
- 9月18日14:00 PDTに Vanessa と Michael が担当範囲を決めた。9月18日発行の確定版は `MDR-LDI-20250916-LR-01-R02`。Chloe は根拠句・所在・競合句・疑問点を単独で集め、署名時の処置と分類は Vanessa と Chloe が共同で確定する。単独作業から回す時点では処置確定欄を空ける。
- 独立した連絡 “Monday evidence handoff” は9月19日11:03 PDTに Vanessa → Chloe。 `Evidence handoff desk card.pdf` を添付し、22日の14:00 PDTまでに根拠をそろえるよう依頼する。
- 9月22日に練習外の開発記録6件（H01〜H06）で引渡しを開始し、14:00 PDTに Vanessa と Chloe が共同確認。4件は届いた所在で足り、H04（取消しの機器の特定）と H06（追記が指す欄）だけ別の箇所を開いた。6件とも二人で処置を確定し、練習32件の集計や単独担当の範囲は変えない。

## Dawsonとの点検記録用途評価の費目突合（2025年11月）

- Vanessa Nguyen（Mercer Document Research Inc）と Scott Marquez（Dawson Industrial Documents Inc）の共同研究費申請準備。日付・メール時刻は PST。Scott のアドレスは `scott@dawson-industrial.example`、Mercer は `vanessa@mercer-document.example`、`michael@mercer-document.example`、`imran@mercer-document.example`。
- 11月4日付の現場案 `MDR-LDI-20251104-RP-01-R01` は W1 端末手配・現場接続、W2 振分け・再確認、W3 工数突合・報告。W1 は USD 9,000 の別建てで未承認。11月18日の手書き控えも元の番号と印刷面を保持する。
- Scott の11月5日付費目説明では、Scott 5日×USD 1,400＝7,000、読解担当の合計10日×1,100＝11,000、進行・記録照合3日×1,000＝3,000。労務18人日・21,000、別建ての機器・接続準備9,000を含む Dawson の旧小計は30,000。
- Mercer の11月6日の積算は、Vanessa（準備・振分け・報告）10日×USD 1,200＝12,000、Fatima（参照読解・裁定）6日×1,000＝6,000、Brandon（計時手順・集計）2日×1,500＝3,000。計18人日・21,000。両社とも延べ人日であり、工程の営業日数ではない。
- “Dawson inspection evaluation estimate” は11月5日09:42 Scott → Vanessa、`Dawson research cost notes.pdf` を添付。2通目 “Re: Dawson inspection evaluation estimate” は11月7日13:16 Vanessa → Scott、1通目を引用し新規添付なし。元メールの Message-ID は `<9cb6d0c5-fc1a-4821-8f45-ae360001bed7@dawson-industrial.example>`。
- 独立した連絡 “Dawson reading days and bench scope” は11月12日09:51 Scott → Vanessa。端末なしでも Dawson の労務18人日を維持すると確認。引用・添付なし。
- 11月18日14:00の協議は Vanessa、Michael Serrano、Scott、Brandon Romero。現場付きの両社概算 USD 51,000 から導入費9,000だけを除外し、Mercer 21,000＋Dawson 21,000＝42,000（36人日）を用途評価の依頼額とする。予算表は `MDR-LDI-20251119-AW-01-R01`。
- 分担案は11月12日発行 `MDR-LDI-20251112-RM-01-R01` が現場選択肢付き、11月19日発行の同系列 `MDR-LDI-20251112-RM-01-R02` が機器なしの案。

## 点検記録の机上評価の分担と申請準備（2025年11月）

- 既存比較の参照先は「10月の見落とし比較と費用の確認」。11月13日の開発8記録は計時欄の書き込み試行だけに使用し、用途評価の効果を測らない。
- 計画対象は研究室の別系列の120原記録（10月の固定480と試行の開発8は含めない）。A・B各60件を二経路で読み、担当1は A の手作業と B の支援、担当2は逆。両担当とも A から始め、同じ担当に同じ原記録を繰り返し読ませない。予定は120組・240読解行。
- Vanessa が入力と振分け出力を用意し、Dawson の担当者が有効な処置・根拠・時間を原記録ごとに返す。Scott は進行を管理。Fatima は独立参照を管理して読解の確定後に不一致を裁定し、Brandon と Vanessa が工数を照合する。
- 人の実作業秒には読解と必要な修正、支援側の振分け確認を含める。中断・待機と機械処理時間は同じ工数に混ぜない。両経路完了の原記録で支援あり秒−手作業秒の中央値と対象件数を示し、A・B別の内訳と経路別の欠測理由を残す。
- Michael が11月18日に、設備購入なしで計時表・処置不一致の根拠事例・比較集計を成果にできると確認。机上用途評価には現場の接続、受付からの応答時間、稼働計測、効果保証を含めない。用途評価計画は11月21日付 `MDR-LDI-20251121-RP-01-R01`。
- “Inspection use evaluation for review” は11月21日14:33 Vanessa → Michael、確認希望は24日15:00。`Use evaluation plan.pdf` と `Dawson budget reconciliation.xlsx` を添付。元メールの Message-ID は `<f39b2a5a-e85c-4f28-8b96-2d5fae6bb2e1@mercer-document.example>`。
- 2通目 “Re: Inspection use evaluation for review” は11月24日11:07 Michael → Vanessa、11月21日メールを引用し新規添付なし。計時表・不一致事例・工数比較の記載で申請準備を続けることを認めた。
- 独立した連絡 “Dawson application working papers” は11月26日10:21 Vanessa → Scott。`Use evaluation plan.pdf`、`Inspection evaluation roles.docx`、別添の `Dawson budget reconciliation.xlsx` を送付。Scott の担当確認待ちで、外部資金の採択や支払の記録はない。

## 12月の固定評価での同予算比較（2025年）

- 12月の時刻は PST。対象は8月7日に固定した長文点検の評価480件、参照が要処置の180件。予測が非要処置の場合だけ見落としに数え、系列キーと参照は入力に入れない。
- 窓の表記順は A＝冒頭2,048、B＝先頭1,536＋末尾512、C＝冒頭2,560、D＝先頭1,536＋末尾1,024。本文が予算内なら全文を元の順で一度だけ渡し、予算超過時も窓は重複させない。モデル、トークナイザー、本文外の制御トークン、参照は10月と同じ。
- 12月3日に Emily が開発区画で境界経路を修正し、予算ちょうどと前後1トークンを確認。Emily と Vanessa は12月4日に B、5日に C を採点し、10月の A・D と合わせた。既測 A・D の成績は上書きしない。
- 本文長2,048以下／2,049〜2,560／2,561以上で評価136／92／252件、うち参照要処置50／34／96件。前者136件では4窓の入力が同一、中間92件では C・D が同一。同予算内の選択後本文トークン数は記録ごとに等しい。
- A・B・C・D の見落としは順に37・19・26・11件。冒頭のみ／両端のみ／両方／いずれもなしの順で、A対B は22／4／15／139、C対D は18／3／8／151件。対内の純減は18件と15件。
- 採点の依頼メールの1通目 “December inspection runs” は12月2日09:18、Vanessa → Emily。2通目 “Re: December inspection runs” は同日11:42、Emily → Vanessa、1通目を引用。両方とも添付なし。返信の参照先は原稿の親メールの Message-ID。

## 同予算で判定が入れ替わった点検記録

- Fatima と Vanessa は12月9日14:00に逆方向の例を読んだ。根拠句の位置は元本文の1始まりのトークン位置で、四分位帯は句の末端で決める。根拠の残存と要処置を予測したかは独立に記録する。
- LD-214 は3,000本文トークン、根拠は末尾の 2,842〜2,860 にある署名時の使用停止（Remove from service）。冒頭2条件は非要処置、両端2条件は要処置を予測した。
- LD-367 は2,970本文トークンで 1,790〜1,813 の修理指示（Repair required）。LD-409 は3,000本文トークンで 1,750〜1,770 の期限条件節を伴う再点検（Repeat inspection）。10月の A 対 D で D だけが落とした2件に、この読解で照合IDを付けた。
- LD-367 は A・C で要処置、B・D で非要処置。LD-409 は A・B・C で要処置、D で非要処置。両例とも根拠の全文は A・C に入って B・D に入らず、LD-409 の B は期限条件節がなくても要処置を予測した。
- 終端四分位に有効な根拠句が終わる回復は、A対B の22件中18件、C対D の18件中14件。両端で新たに落とした4件と3件では有効な根拠句の末端は全本文の50%超〜75%にある。

## 12月の同長計時と研究会での確認

- 12月11日に Brandon と Emily が同じ480件の単一パスを同一機器・順序・並列度で4窓各3反復。本文準備開始からその一巡の予測完了までを、入力準備・ホスト・加速器の重なりのない区間に分け、モデル読込とウォームアップは区間外とする。
- A・B・C・D の一巡合計の中央値は52.0／52.3／60.0／60.3秒。中央値を与えた反復の区間秒（入力準備／ホスト／加速器）は順に4.0／6.2／41.8、4.2／6.2／41.9、4.3／6.5／49.2、4.5／6.5／49.3。
- 考察初稿と Fatima の変更履歴入り控えは `MDR-LDI-20251215-RM-01-R01`（Issued 12月15日、変更履歴は16日11:08）。17日の独立した比較報告は `MDR-LDI-20251217-RM-01-R01`。
- 12月18日14:00、Vanessa・Michael・Emily・Fatima・Brandon の研究会。長さだけで10月の差全体を説明する仮説を退け、末尾へのアクセスの寄与と逆方向の入替りを研究結果に残す。用途採用は引き続き保留。
- 独立した回覧 “December window comparison for filing” は12月19日10:34、Vanessa → Michael・Emily（Cc Fatima・Brandon）。December matched window comparison.pdf と December prediction switches.csv を添付。

## サンディエゴのフォーラムの参加登録と手配（2026年2月）

- Applied Document Research Forum の Charlotte Pearson（`charlotte@adr-forum.example`）が案内。登録は2月6日17:00 PST まで、1名 USD 260。Vanessa の2月5日決済控えは ADRF-628 の1枚。登録案内は料金の照合用。
- 当初案は2月11日往路・12日朝受付・13日復路。2月4日の連絡で受付が11日08:15に繰り上がり、12日14:30終了は維持。Michael は直行便と10・11日の2泊、見積 USD 1,480 の案の手配を認めた。
- 直行往復は Westfold Air WF-3861、2月5日発券・支払 USD 510。2月10日 WF 214 サクラメント08:35→サンディエゴ10:05、2月12日 WF 219 サンディエゴ17:20→サクラメント18:50。時刻はすべて PST。
- Seaward Court Hotel は予約 SH-7316、宿泊は2月10・11日夜、12日退室。1泊 USD 270＋税30、2泊 USD 600 は12日決済、フォリオ SC-5162。正式旅程の Word と PDF は MDR-TRV-20260206-IT-01-R01、発行2月6日。
- 独立メールは “February attendee registration” Charlotte → Vanessa 2月2日09:14（参加登録案内添付）、“Wednesday check-in at the forum” Charlotte → Vanessa 2月4日09:28（受付変更）、“San Diego travel arrangements” Michael → Vanessa 同日14:18（手配了承）。後2通は添付なし。

## フォーラムの旅費申請と証憑突合（2026年2月）

- 地上移動の紙控えは Juniper City Cab の JC-3148（2月10日10:52 空港→ホテル、USD 48）と JC-3226（2月12日15:58 ホテル→空港、USD 62）。2月13日付の同一スキャンの第1頁と第2頁を各申請明細に対応させる。
- TR-268 は Vanessa の旅費申請番号。2月16日の初回と Imran のコメント付き返却版は MDR-TRV-20260216-CL-01-R01、6行 USD 1,740（ADRF-628 の USD 260 が二重）。同日10:25の手元の訂正メモは受入済み。
- 同日提出版 MDR-TRV-20260216-CL-01-R02 は重複1行だけ除き、参加費260＋航空510＋宿泊600＋地上移動48＋62＝USD 1,480。正規の参加費1行に ADRF-628 の領収書1枚を残す。
- 2月16日 PST のスレッドは “ADRF travel claim for review” 09:12 Vanessa → Imran（初回 Word 添付）、続いて “Re: ADRF travel claim for review” 09:56 Imran → Vanessa（初信を引用、コメント付き Word 添付）。
- 同日11:19 “ADRF travel claim submission” は Vanessa → Imran の独立メール。R02 の Word、証憑照合 XLSX、参加費・航空・宿泊の各 PDF、タクシー2頁のスキャン PDF を添付。Vanessa と Imran は `vanessa@mercer-document.example`、`imran@mercer-document.example`。
- 同日15:38 “TR-268 received” は Imran → Vanessa の独立した受付通知（添付なし）。5明細・4証憑ファイルで受付、事務処理待ち。17日に Vanessa は支給記録なしのまま手元控えを整理し、Dawson との共同研究費申請 USD 42,000 から分けた。

## 3月の点検票の受け取りと改頁照合（2026年）

- Joshua Ramirez と Emily Chen は研究室の別系列300票を照合。Joshua が3月3日に2025年8月7日固定の学習・開発・評価との系列重複0を確認し、票番号と頁番号で原票を照合する。固定評価480件・区画・参照ラベル・既存出力を維持し、予測採点は行わない。
- 版面の順は単欄（Single column）／継続欄付き（Continuation panel）／図表併載（With exhibits）。票番号帯 PR-001〜120／PR-121〜220／PR-221〜300、母数120／100／80。一般の頁ヘッダ・頁番号は今回の欄ラベル候補の範囲外。
- 1通目 “March inspection source check” は3月2日09:24 PST、Vanessa → Joshua・Emily。2通目 “Re: March inspection source check” は3月3日10:12 PST、Joshua → Vanessa・Emily。2通目は1通目を引用し、いずれも添付なし。
- 3月6日の文字一致候補は1票につき1箇所で20／16／12、計48票。9〜11日の原票照合で反復見出し16／13／10、本文での旧処置再掲4／3／2と確認した。残る252票に候補はない。

## 3月の見出し除去で読んだ原票と欄位置条件（2026年）

- 単欄の PR-068 は頁1と頁2の固定欄 “Disposition note” が反復し、後出を除去できる。単欄の PR-074 は頁1の固定欄 “Disposition note” に仮の使用停止があり、頁2では同じ語句で始まる本文中に旧停止を再掲する。頁2末で停止を解除して次のシフト前の再点検を指示する。
- PR-074 の頁2頭の文は “Disposition note: The previous shift placed the return damper out of service.”、署名前は “Lift the hold. Repeat the inspection before the next shift.”。欄のラベルと同じ語句で始まるため、行ごとの一律除去では旧処置の主語と範囲が落ちる。
- 継続欄付き PR-186 は旧再点検の条件を本文で再掲して Engineering review に替える。図表併載 PR-264 の “Follow-up” は前頁から続く表の列見出しで、手確認対象。Joshua の PR-074 の控えでは本文再掲に “history — keep” と書き、署名前の処置にも別の照合印を付けた。
- 比較は無削除／文字一致で候補全除去／欄位置照合の3条件。欄位置は隣接頁で同じラベルが確認済みの同じ固定欄にあり、頁内位置が欄の基準線から2 mm以内で、本文・図表枠の外にある場合だけ後出を除く。図表枠を優先して除去対象から外す。
- 本文損失は順に0／9／0票、反復見出しの除去は0／39／31票。欄位置条件の版面別の除去14／11／6、本文再掲の保持4／3／2、図表を手確認に残す2／2／4。手確認8票は原票照合で反復と確認した39票の内数だが、条件の出力では除去せずに保持する。

## 3月の抽出比較報告と研究会の判断（2026年）

- 比較報告は3月16日発行 `MDR-LDI-20260316-RM-01-R01`、17日10:25 PDTの Emily コメント控えも同じ発行情報を保持。指摘は手確認8票を独立欄にし、比較母数300票と候補48票を区別すること。18日発行の改訂は `MDR-LDI-20260316-RM-01-R02`、PDFも同じ版と発行情報。
- 3月20日14:00 PDT、Vanessa Nguyen・Michael Serrano・Joshua Ramirez・Emily Chen・Fatima Rahman。文字一致での全除去は不採用、欄位置条件は別系列300票での研究手順の候補。Joshua は照合位置を保管、Emily は図表8票の手確認を担当し、Fatima は固定評価の扱いを維持する。
- 回覧 “March page break findings” は3月23日10:36 PDT、Vanessa → Michael・Emily・Joshua（Cc Fatima）。Page break extraction comparison.pdf と Extraction results by layout.csv を添付。3月2〜3日の照合依頼とは別便で、同じ Mercer の既出アドレスを使う。

## 半期面談で照合した再評価の根拠

- 2026年5月25日に確認した既存記録は下の8件（12月3件、1月1件、3月3件、4月1件）。件数は記録数で、異なる評価・開発・原票の件数は合算しない。
- 1. `Documents/長文点検記録分類/Long-documents/Inspection evidence reading brief.pdf`（MDR-LDI-20251210-RM-01-R01）。Vanessa と Fatima の逆方向事例の読解。LD-214 と LD-409 で有効句が窓に残ることと要処置予測を区別する。
- 2. `Documents/長文点検記録分類/Cost-discussions/Compute timing by window.pdf`（MDR-LDI-20251212-RM-01-R01）。Brandon と Emily の同長計時を Vanessa が参照。同一480件、各3反復の一巡中央値。各予算内0.3秒差と10月の18%費用指数は別。
- 3. `Documents/長文点検記録分類/Long-documents/December matched window comparison.pdf`（MDR-LDI-20251217-RM-01-R01）。Vanessa と Emily が不足窓を測り、固定480件のうち要処置180件で同予算の見落とし37／19、26／11を比較。用途採用は保留。
- 4. `Documents/Lab-meetings/2026/Jan 12 - Reading decisions.docx`（MDR-STI-20260112-LR-01-R01）。Vanessa と Nicole の開発誤分類160件の読解。否定の作用域41件と個別に読む119件を分離し、固定評価を再採点せず考察を直した。
- 5. `Documents/Data-descriptions/Mar 9 - Page match desk sheet.xlsx`（MDR-LDI-20260309-AW-01-R01）。Joshua と Emily の原票照合用ワークシート。結果件数の根拠は6番で、ここでは票番号・頁・欄・原文への戻り方を参照する。
- 6. `Documents/長文点検記録分類/Long-documents/Page break extraction comparison R02.docx`（MDR-LDI-20260316-RM-01-R02）。Vanessa の抽出比較。別系列300票・反復候補48票で位置条件は除去31、本文再掲保持9、図表手確認8。固定評価480件を更新しない。
- 7. `Documents/Publications/Revision/Case split audit memo.pdf`（MDR-STI-20260324-RM-01-R01）。Vanessa が4月固定割付2,804／935／935と3区画間の共有案件0を、Joshua の照合表・受領証跡で検証できる範囲に整理した。公開用の集計から個々の結合は戻せない。
- 8. `Documents/Publications/Revision/Short intake comparison conditions.xlsx`（MDR-STI-20260427-AW-01-R01）。Vanessa が用意し Emily が改稿への反映を点検した6条件。学習多数クラスと線形分類器は同じ固定評価935件、開発誤分類の読解は別。

## 5月25日の半期面談と次期の比較確認

- 振り返りは2025年12月〜2026年5月。Vanessa の初稿で裏付けを確認できた発表実施は0件。フォーラム参加の控え1件と短文原稿の準備中1件は別欄で、5月15日の受領予定だけでは送付・受理・発表を確定しない。
- 自己評価初稿は MDR-SR-20260512-RM-01-R01、Issued 5月12日。5月14日の Michael の変更履歴入り控えはこの発行情報と著者 Vanessa を保持。5月18日改稿は同系列の R02。
- 5月19日に Emily が予備読解した2件は12月の同予算報告と3月の短文の割付監査メモ。前者で評価480／要処置180と窓は読め、後者で区画件数は読めたが、個々の本文への割付には Joshua 管理の資料が要った。
- 5月25日14:00〜14:45 PDT、Sacramento で Vanessa と Michael の二人。根拠一覧 MDR-SR-20260520-AW-01-R01 の8件を確認し、面談記録 MDR-SR-20260525-LR-01-R01 に研究貢献と次期の確認項目を残す。
- 次期は、説明を受けていない読み手が保存資料で評価対象・除外、比較条件、参照と分母を復元し、不足の所在を残せるかを確認する。対象は短文の2025年4月固定評価と同年12月の長文同予算比較の2件。再採点を求めない。
- Joshua が6月5日までに権限付き資料への案内を用意し、Emily が6月12日までに独立読解、Vanessa が不足を取りまとめ Michael と確認する。5月時点ではいずれも次期の予定。
- 事前資料の根拠一覧と、面談後も同じ一覧を再添付する。「Reevaluation contributions.pdf」は MDR-SR-20260526-RM-02-R01 の研究貢献概要。次期の読み手用の確認票は「Comparison readback checklist.pdf」。
- 面談の依頼 “May research review preparation” は5月7日09:18 PDT、Michael → Vanessa、初稿の期限は5月13日。添付なし。
- 自己評価のスレッドは① “May self review draft” 5月13日09:26 PDT、Vanessa → Michael、初稿DOCXを添付。② “Re: May self review draft” 5月14日11:19 PDT、Michael → Vanessa、①を引用しMichael のコメント付きDOCXを添付。
- “Evidence for the May review” は5月22日09:38 PDT、Vanessa → Michael。根拠一覧XLSXと面談用PPTXを添付する独立の連絡。
- “May review follow-up papers” は5月27日09:13 PDT、Vanessa → Michael。研究貢献概要PDFと根拠一覧XLSXを添付する独立の連絡。
- “June comparison readback” は5月27日13:12 PDT、Vanessa → Emily（Cc Joshua）。次期の確認票PDFを添付する独立の連絡。

## 次期のChloeの読解指導引継ぎ

- Vanessa の研究評価とは別に、2025年9月18日の分担を次回も用いる。Chloe は長文の開発記録から根拠句・所在・競合句・疑問を単独で揃え、署名時の処置と分類を Vanessa と一緒に確定する。
- 次回は未使用の開発記録4件。Chloe の根拠の下見は6月4日11:30 PDTまで、二人の共同確認は同日14:00。固定評価や Vanessa の面談資料は指導に使わない。
- ① “June inspection reading handoff” 5月28日11:04 PDT、Vanessa → Chloe、引継ぎPDFを添付。② “Re: June inspection reading handoff” 同日15:20 PDT、Chloe → Vanessa。①を引用して日程を了承し、新規添付なし。

## 6月24日の誤振分け引継ぎの模擬観測（2026年）

- 6月19日の相談を受け、6月22〜23日に Brandon Romero と Vanessa Nguyen が別の模擬24案件を用意した。6月8日の800文書、独立した次回の分類評価、実窓口の計測とは別。6月23日の閾値資料の控えを作った時点で観測はまだ始めていない。
- 6月24日（PDT）の3枠は日程変更／進捗照会／見積依頼。各8件で順に RH-01〜08／RH-09〜16／RH-17〜24。誤着先→正しい担当役は confirmation queue → scheduling、cancellation desk → status desk、work intake → estimates。
- 各枠の初回到着は09:10／10:40／13:10、以降8分おき。枠終了は10:20／11:50／14:20。各枠のケース順に到着→検知の分は共通で 2, 3, 2, 4, 3, 2, 4, 3。
- 検知→転送の分は枠順に (3,4,2,5,3,4,6,2)／(4,3,5,2,4,3,5,3)／(5,2,4,6,3,5,4,2)。転送は24件とも送信側の控えに残る。
- 転送→受領の分は (2,空,3,4,2,5,空,4)／(3,空,4,2,5,2,空,6)／(4,空,5,6,3,4,空,3)。空欄は RH-02・07・10・15・18・23。受け手側の同一キーの受領印が観測終了まで確認できなかった6件で、終了時に実際に未受領だったかは不明。
- Vanessa が開始時刻と進行を控え、Brandon が観測票に記入し、正しい担当役の受領印を Emily が6月25日にケースキーで照合した。手順PDFは MDR-CA-20260623-RP-01-R01、記入済み観測票は MDR-CA-20260624-AW-01-R01。
- 1通目 “Wednesday handoff rehearsal” は6月23日13:24 PDT、Vanessa → Brandon・Emily、Handoff rehearsal brief.pdf を添付。2通目 “Re: Wednesday handoff rehearsal” は24日15:02 PDT、Brandon → Vanessa・Emily、1通目を引用し Brandon handoff worksheet.xlsx を添付。
- 上の2通の Message-ID は順に `<9a45f359-2f32-4b15-95f8-767ae625b664@mercer-document.example>`、`<e8bb335c-270d-4e8c-9ce4-0ec37d9fc249@mercer-document.example>`。2通目の In-Reply-To と References は1通目を使う。

## 6月の引継ぎ端点の訂正と研究会（2026年）

- 6月25日の初稿は受領印なし6件だけに転送時刻を代入し、検知からの24件の中央値を6分とした作業値。Emily が同日指摘し、18件だけの受領所要と未観測6件に分けた。検知→受領の観測18件は4〜12分、中央値8分。各枠の受領観測6件ずつの中央値は日程5.5／進捗8／見積9分。
- 受領時刻と、それを使う到着→受領・検知→受領の差は6件とも空欄。経過図に限り観測終了を検知からの分で打ち、転送点、受領点、観測終了点を区別する。観測終了を受領時刻や受領時間の下限として扱わない。
- 内部の初稿は MDR-CA-20260625-RM-01-R01、Issued June 25。Emily のコメント付き控えも発行情報と著者 Vanessa を保持。改稿は同系列 R02、Issued June 30。6月30日の回覧報告 MDR-CA-20260630-RM-01-R01 は別文書。
- 6月29日14:00〜14:40 PDT、Vanessa、Michael Serrano、Brandon、Emily が研究会。誤着に気付いた記録を起点、正しい担当役の受領印を終点にし、到着を別欄、転送を中間点、依頼者への訂正と最終処理を区間外とした。
- 研究会資料は MDR-CA-20260629-LM-01-R01、議事録は MDR-CA-20260629-LR-01-R01。Michael は模擬24件全体の復旧時間としての報告を見送り、Brandon に実窓口での受領記録と負担の検討、Emily に回覧の未観測表示の確認を頼んだ。用途採用・設定変更の決定は行っていない。
- 独立した回覧 “June handoff rehearsal findings” は6月30日11:26 PDT、Vanessa → Michael・Brandon、Cc Emily。Handoff rehearsal findings.pdf と Handoff intervals by window.tsv を添付する。

## 8月のR184日程変更の対照読解

- 2026年8月5日、Fatima と Vanessa は7月16日14:20 PDTの固定比較から、参照 Reschedule の100通を採点IDで両 Top-1 予測と一対一で突合した。本文1通を単位とし、固定参照・予測・採点は更新しない。
- R173のみ見落とし5／R184のみ見落とし16／双方見落とし4／双方正答75。R173 は9/100、R184 は20/100が見落とし。正誤が動いたのは21通（新たに16通、解消5通）で、FNの純増は11通。双方見落とし内の予測先の違いは正誤の移動に含めない。
- 8月11日、見落としを含む25通に加え、双方正答75通から、予約対象・日時表現の役割・言い回しが近い12通を選んだ。対を付けた見落としは R184のみ6／R173のみ3／双方3。残る13通の見落としも読み、双方正答の未読63通は読解表に入れない。
- 各ファイルの読解IDは突合後に振った RD-01〜RD-100。R173のみ見落としは RD-08・32・43・67・95、双方見落としは RD-04・38・81・93。
- R184のみ見落としは RD-02・11・14・19・23・27・30・35・49・51・58・63・69・76・86・98。上の3群にないIDは双方正答で、両予測とも Reschedule。
- R173のみ見落としでは RD-43 が Cancel request、RD-95 が Job status、残り3通が Schedule check。R184 の予測は5通とも Reschedule。
- R184のみ見落としでは RD-14・35・76・98 が Cancel request、RD-51・86 が Job status、残り10通が Schedule check。R173 の予測は16通とも Reschedule。
- 双方見落としの予測は R173／R184 順で、RD-04 が Schedule check／Schedule check、RD-38 が Job status／Job status、RD-81 が Cancel request／Schedule check、RD-93 が Schedule check／Cancel request。
- 12組の読解ID（焦点→双方正答）は、R184のみが RD-11→17、27→46、35→59、51→73、58→64、76→89、R173のみが RD-08→21、32→54、43→61、双方が RD-04→05、38→65、81→71。各略記の右側も RD- を付ける。
- RD-27 “The lift inspection is booked for Tuesday. Could we make that Thursday instead?”／RD-46 “Could you move the lift inspection from Tuesday to Thursday?”。どちらも点検の希望枠が木曜で、前者は “that” と “instead”、後者は “move” が置換を支える。
- RD-58 “Could you give me the next open slot instead of my current booking?”／RD-64 “Could you move my current booking to the next open slot?”。曜日名も具体的な元・希望日時もなく、現在の予約を次の空きへ置換する依頼。
- RD-81 “Please cancel the old slot and put the same visit down for Friday.”／RD-71 “Please move the booked visit to Friday and release the old slot.”。金曜に同じ来訪を移す要求で、旧枠の取消しはその手順。
- RD-32 “The meter visit is set for Wednesday. Please switch it to Monday.”／RD-54 “Please move our Wednesday meter visit to Monday.”。希望枠を月曜へ置き換える対で、曜日名を含む変更を R184 が拾った例。
- 2026年8月13日14:00 PDT、小会議室Bで Vanessa・Fatima・Emily が読解。8月19日に Vanessa が曜日語だけで純増を説明する旧仮説を撤回した。参照は7月改訂の判定基準 MDR-STI-20240513-GD-01-R02。選んだ対照は診断用で、特徴の因果や母集団での頻度は推定しない。
- 仮説の撤回メモは MDR-STI-20260819-RM-01-R01（Issued August 19, 2026）。Emily のコメント付き控えは文面・番号・発行日を保持し、別の改訂版番号を発行しない。
- 回覧用の例集は MDR-STI-20260818-RM-01-R01（Issued August 18, 2026）。別添の4行集計とともに Mercer 内部だけで扱い、7月に認められた口頭発表の資料・範囲は更新しない。
- “July Reschedule reading pull” は8月3日09:26 PDT、Vanessa → Fatima の依頼。8月5日午前までの突合を頼む。独立メールで添付なし。
- “Aug 13 - Room change” は8月13日09:03 PDT、Imran → Vanessa・Fatima・Emily。14:00枠を維持して小会議室Bへ変更。独立メールで添付なし。
- 1通目 “Reschedule readings for lab review” は8月18日14:22 PDT、Vanessa → Emily・Fatima・Michael。“R184 Reschedule paired readings.pdf” と “Reschedule prediction overlap.csv” を添付。
- 2通目 “Re: Reschedule readings for lab review” は8月19日09:41 PDT、Emily → Vanessa、Cc Fatima・Michael。1通目の本文を引用し、新規添付なし。Emily は emily@mercer-document.example、Imran は imran@mercer-document.example。
- 8月20日15:00 PDT、Vanessa・Michael・Fatima・Emily の内部研究会で撤回を確認。Vanessa と Emily が固定評価外で曜日と対象をそろえた置換依頼／空き照会の対を設計し、Fatima が予測を見る前に両文を確認する。8月26日回覧は設計までで、新作例の採点は次回。

## 9月の長文点検記録の昼間再生

- 2026年9月9日13:00 PDTに Brandon Romero と Vanessa Nguyen が机上再生。8月の評価4,000件・費用用10,000件と系列を共有しない2,400原記録を両案で同じ順に用い、開始時は空。9月8日発行の測定条件は MDR-LDI-20260908-RP-01-R01。
- 仮想PDTは11:00〜15:00の15分枠16個。12:00〜12:15に360件、他の各枠に136件。枠内の到着は開始から floor(900×j/N) 秒（jは0〜N−1）、全体の受付順を LD-0001〜LD-2400 とする。
- 枠内で本文トークン数1,800・2,600・3,200・3,600を順に反復。冒頭のみは最大2,048本文トークン1回。二度読みは同じ初回の後、3,200超の600件（昼の360件では90件）だけ先頭1,536＋末尾1,024で再推論し、その出力で置き換える。初回出力は再推論対象では内部の中間点。
- 各案で同じ仮想ワーカー1台。初回3秒、再推論5秒を占有し、中断なし。再推論は初回出力時刻に同じ待ち列の末尾へ入り、登録時刻順、同秒は初回を先、次いで原記録キー順。時刻は実機の計測値ではない。
- 受付から最終出力までを原記録単位で測る。到着・完了の枠は開始を含み終了を含まない。境界のスナップショットは同秒の処理直前で、未完了は受付済みで最終未出力、待機はそのうち次の推論開始を待つ原記録（実行中を除く）。
- 時間帯別CSVは案ごとに16到着枠と15:00の排出枠。両案とも受付・最終出力各2,400件。冒頭のみの最終記録は14:59:56、二度読み案は15:00:01（LD-2400）。
- 12:00枠の両案の最終出力は299／216、12:15枠は197／211、12:30枠は136／205件（冒頭のみ／二度読み）。12:00枠に出力された二度読み案216件には11:45枠到着のLD-0544が1件含まれ、12:00到着群に限ると12:15前に最終出力したのは215件。
- 12:15直前の未完了は61／145件、待機は60／144件。12:30直前の未完了は0／70件、待機は0／69件。待機図は12:00〜12:45の毎分境界直前を示し、12:45には両案とも待機0件。
- 12:00枠の到着360件について、最終所要の中央値／p95／最大は冒頭のみ93／174／183秒、二度読み案281.5／817／850秒。中央値は中央2値の平均、p95は昇順の第342値（nearest rank）。二度読み案の同枠到着群の最後の最終出力は12:29:07。

## 昼間再生の端点訂正と研究会

- 9月10日13:54の作業草稿 MDR-LDI-20260910-RM-01-R01 は二度読み案の初回出力のp95 450秒と12:15直前の124件を完了集計として使用。9月11日09:43に Emily が同じ発行情報の控えへ指摘を記入し、9月14日発行の R02 と照合表 MDR-LDI-20260914-AW-01-R01 で保存済みの最終時刻に訂正した。
- LD-0720は受付12:07:17、初回出力12:11:09、最終出力12:17:05（差356秒）。二度読み案の12:00到着群360件のうち12:15前の初回出力は236件、最終出力は215件。LD-0905の受付12:15:00は次枠に入る。
- 9月24日13:30〜14:15 PDTに Vanessa、Michael Serrano、Brandon、Emily、Fatima Rahman が研究会。Vanessa と Brandon が報告し、遅れが集中する時間帯を所見とした。応答時間・許容負担・再審議日は未設定、現行の担当者確認と用途保留を継続。議事録と配布PDFは MDR-LDI-20260924-LR-01-R01。
- “Daytime replay for Wednesday” は9月8日13:40 PDT、Vanessa → Brandon・Emily。Daytime replay conditions.pdf を添付。
- 別スレッドの1通目 “Endpoint check on noon timings” は9月10日14:06 PDT、Vanessa → Emily、Cc Brandon。Noon timings - working draft.docx を添付。
- 同スレッド2通目 “Re: Endpoint check on noon timings” は9月11日09:58 PDT、Emily → Vanessa、Cc Brandon。1通目を引用して返信ヘッダをつなぎ、Noon timings - Emily comments.docx を添付。
- “September inspection replay findings” は9月25日10:02 PDT、Vanessa → Michael・Brandon・Emily・Fatima。Sep 24 - Peak replay discussion.pdf と Arrivals and finishes by window.csv を添付。

## 9月の曜日をそろえた日程変更と空き照会

- 2026年9月24〜25日、Vanessa と Emily が固定評価の外で36対を作った。各対で既存予約の文脈・予約対象・希望曜日をそろえ、依頼を既存枠の置換（Reschedule）または空きだけの質問（Schedule check）にする。8月26日の設計 MDR-STI-20260826-RP-01-R01 と短文受付の7月改訂基準を参照。
- 変更側の表現で WP-01〜12 は Move verb（移動を明示する動詞）、WP-13〜24 は Replacement phrase（instead などの置換句）、WP-25〜36 は Slot instruction（既存予約を特定して希望枠への割付を指示）。A/B 列は奇数対が変更／照会、偶数対が照会／変更。Fatima へ渡す本文と導入スライドには割付・群・予測を出さない。
- 9月24日発行の草案と9月25日の Emily のコメント付き控えは同じ MDR-STI-20260924-RM-01-R01。翌朝のコメント後に発行した設計書は別文書の MDR-STI-20260925-RP-01-R01。
- 9月28日11:20 PDTに Fatima が予測を開く前に両文の読みと根拠句を確定。照会文が既存枠の変更とも読める WP-02・11・14・23・26・35 を対ごと除外。各群とも候補12・除外2・採用10。除外文は読解時の表記で保管し、今回の照合用に直さない。
- 除外理由は WP-02 が “switch if there’s room” の条件付き変更、WP-11 が “instead” による既存枠の置換、WP-14 が “Would Friday work for that visit?” による変更の打診、WP-23 が “put me down if it’s free” の条件付き割付、WP-26 が “hold that slot for us” の枠確保、WP-35 が “what openings can you move us into?” の移動の依頼。
- 共有する例の本文（変更／照会）。WP-05 “Our meter visit is booked. Please move it to Thursday.”／“Our meter visit is booked. Is there any availability for it on Thursday?”。WP-14 “Our lift inspection is booked. We’d like Friday instead.”／“Our lift inspection is booked. Would Friday work for that visit?”。
- 共有する例の本文（変更／照会）。WP-17 “The gauge check is already booked. Could we have Monday instead?”／“The gauge check is already booked. Is there an opening for it on Monday?”。WP-21 “We have a valve inspection on the calendar. Tuesday in place of our current slot, please.”／“We have a valve inspection on the calendar. Are any Tuesday slots open for it?”。
- 共有する例の本文（変更／照会）。WP-28 “We have a pump inspection booked. Please put that visit down for Friday.”／“We have a pump inspection booked. Could you tell me whether there is an opening for it on Friday?”。
- “Weekday pairs for Monday reading” は9月25日15:26 PDT、Vanessa → Fatima の独立メール。9月28日11:20までの読解を依頼し、Sep 28 - Pair reading exercise.pptx と Weekday wording pairs.xlsx を添付。

## 曜日対の固定予測と9月30日の研究会

- 9月28日午後、Joshua が WP キーを採点IDや案件キーと混ぜずに採用30対60本文を引き渡し、Emily が7月16日固定の R184 に本文だけを通す。A を全行の変更側に置いた誤表示は WP-28 で気付き、WP＋A/B で突合し直してから集計。7月の結果と8月の読解記録には足さない。
- 結果は「両文正答／同一ラベル／逆転／その他の片側誤り／その他」の順に排他的に決める。Move verb は8／1／1／0／0、Replacement phrase は6／3／1／0／0、Slot instruction は5／3／1／1／0。全体19／7／3／1／0、母数は採用30対。
- 同一 Schedule check は WP-04・16・17・27、同一 Reschedule は WP-21・31・36。逆転（変更→Schedule check、照会→Reschedule）は WP-09・19・28。その他の片側誤りは WP-33（変更→Reschedule、照会→Job status）。除外6対とこれらの11対以外は両文正答。
- 9月30日14:00〜14:45 PDT、Vanessa・Michael・Fatima・Emily が研究会で WP-17・21 の同一ラベルと WP-28 の逆転を別に読む。次は Vanessa が希望日の記載、Emily が変更を求める動詞を単独で変える案を出し、Fatima が予測前に読む。実施日は未定。
- 同日の議事録 Word と PDF は MDR-STI-20260930-LR-01-R01（Issued September 30, 2026）。19/30は採用した作例対の所見で、受付全体への推定・固定評価のF1・対外発表資料には使わない。
- “Weekday pair review decisions” は9月30日16:02 PDT、Vanessa → Michael・Emily・Fatima の独立メール。Sep 30 - Weekday pair decisions.pdf と R184 results by request wording.csv を別々に添付。

## 4月固定予測の再抽出と案件の照合（2025年11月）

- 11月4日、Joshua が4月3日固定評価の採点ID935件を受領原記録か確認済み別名表で窓口横断キーに結び、欠落・重複ID各0、772案件と確認した。学習・開発や6月の候補92通は照合・抽出に足さない。
- 1／2／3／4通の案件数は638／110／19／5で、対応する本文数は638／220／57／20。最初の1通より後は計163通。位置は固定評価内の受領順で、受領原記録の秒までで並べる。
- 5日の設計草案と Fatima の変更履歴つき控えは `MDR-STI-20251105-RM-01-R01`（Issued November 5）。6日の手順書は別文書 `MDR-STI-20251106-RP-01-R01`。案件一票への集約と、案件キーの重複を消してから採点する試行はどちらも使わない。
- 文書法は935通から935回、案件法は772案件から772回、各々一様・復元で2,000反復。案件法では引いた回数を構成本文すべてに掛け、合計採点本文数は変動する。どちらも保存済み線形分類器の予測と同じ正解から本文単位で得点を数える。
- 各反復で12分類を固定して未丸めの分類別 F1 を等重み平均する。分母が0の分類はこの再抽出の取り決めとして F1 を0にする。今回の全反復で参照12分類に支持があり、元の全935通を1回ずつ数えた点は0.832。
- 中央95%は方法別に昇順の50番目と1950番目を取り、最終報告を小数3桁に丸める。文書法0.805〜0.858（幅0.053）、案件法0.796〜0.866（幅0.070）。4月の予測・参照・区画は保持し、旧0.851を検定や比較の基準にしない。
- 分布図の階級は0.770起点、幅0.010で0.890までの12階級。左端を含み右端を除く。文書法の低い順の反復数は 0／0／1／62／155／387／620／550／196／27／2／0。
- 同じ階級で案件法の低い順の反復数は 3／9／52／135／274／433／475／348／194／64／12／1。分布の横軸は12分類 macro-F1、縦軸は反復数。
- 採点IDの照会は順に “Case keys for the April predictions” が2025年11月3日10:26 PST、Vanessa → Joshua（4日午後まで）、 “Re: Case keys for the April predictions” が4日13:42 PST、Joshua → Vanessa。返信は第1通を引用し、両通とも添付なし。

## 追伸が重なった反復と抽出単位の研究会（2025年11月）

- A-143 と A-286 は4月固定評価の読合せ用の別名。A-143は初信の曜日照会で正解・予測とも Schedule check、追伸の “Is that still the time on your calendar?” は正解 Schedule check・予測 Reschedule。
- A-286はポータルに入れない初信と番号が弾かれる旨の補足で正解・予測とも Access issue。末尾の “Please correct the contact listed on the record.” は正解 Correct record・予測 Access issue。受領位置順に示し、ラベルは変えない。
- A-143の文書184／案件417では、位置別採点回数が1／0と3／3、反復全体で935通・0.812と951通・0.798。A-286の文書1328／案件1362では位置別が0／1／1と2／2／2、全体で935通・0.841と924通・0.857。番号は方法ごとに独立。
- 所見の第1通 “Intake resampling methods for review” は11月7日15:48 PST、Vanessa → Nicole。12日正午を回答希望とし、Intake resampling protocol.pdf と Intake resampling intervals.csv を別々に添付。
- 第2通 “Re: Intake resampling methods for review” は12日10:06 PST、Nicole → Vanessa。第1通を引用し、その日の `HEI-20251112-MR-01-R01`（Intake sampling unit comments.pdf）だけを今回の添付とする。
- 11月14日14:00 PST、Vanessa・Michael・Fatima・Joshua・Emily が案件417と1362の追伸を読む。Michael は案件構成の変動の説明に案件法を使い、文書法は手法比較の参考にすると決める。Fatima は反復表と検算、Joshua は照合証跡、Vanessa は説明資料を保管。
- “Friday intake resampling decision” は14日15:49 PST、Vanessa → Michael・Fatima・Joshua・Emily の独立便。Nov 14 - Intake resampling decisions.pdf と Intake resampling intervals.csv を別々に添付する。Emily の社内アドレスは `emily@mercer-document.example`。
