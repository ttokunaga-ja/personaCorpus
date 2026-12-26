# Nicholas Hargreaves — 事実の台帳

## Whitfield 日本事業の予備調査と現行支払手順

- 2024-04-08、Kenneth Townsend と Nicholas Hargreaves が日本事業の仕入先支払14工程の予備調査を開始。Kenneth は入力の遅さを疑い、Nicholas はシステム更新を先送りし、承認待ちを先に確かめる方針を取った。
- 顧客の現行手順は Whitfield Components Ltd Japan Finance 発行、Kenneth 承認の WCL-JP-FIN-PAY-2024-001（v1.0、2024-04-08）。国内仕入先の通常支払が対象。給与・税金・緊急手動送金は対象外。
- 01 Receive invoice → 02 Check completeness → 03 Enter invoice → 04 Match PO and receipt → 05 Resolve exceptions → 06 Route for cost-centre approval → 07 Approve cost centre。
- 08 Review for Finance approval → 09 Approve in Finance → 10 Build payment proposal → 11 Check payment batch → 12 Authorise bank release → 13 Release payment → 14 Reconcile settlement。05 は該当時のみ通り、例外解消後は再照合してから回付する。
- 役割は AP が01〜06、費用責任者が07、Japan Finance が08・09・14、Treasury が10〜13。
- 07 は請求書・照合根拠・費用負担先が揃ってから、09 は費用責任者承認と例外解消の確認後、12 は支払バッチの照合と二重確認を終えてから承認者へ渡す。差戻し中は承認可能な状態から外す。13 の実行と14 の消込は12 の承認と別工程。
- 診断メールのアドレスは Nicholas が `nicholas@holt-reeves.example`、Kenneth が `kenneth@whitfield-components.example`、Neha が `neha@holt-reeves.example`、Connor が `connor@holt-reeves.example`。
- メール件名「Japan supplier payments — current procedure」。2024-04-08 09:25 BST Kenneth → Nicholas（Cc Neha）、現行手順PDFを添付。10:16 BST Nicholas → Kenneth（Cc Neha、Connor）、同件名に Re: を付けて先信を引用し分析の切り分けを回答（添付なし）。

## Whitfield 支払の面談と引渡条件の確認

- Neha Patel が 2024-04-15〜05-24 に18人を面談。重複なしで、AP 6人、事業部の費用責任者4人、Japan Finance 5人、Treasury 3人。Oliver Hewitt は聞き方と記録の補助。
- 2024-05-29 09:00 BST、Nicholas・Neha・Connor・Oliver がマンチェスターの Holt & Reeves 会議室で工程を検討（Nicholas が09:37に撮影）。14工程と3つの承認待ちの境目を板書し、受領箱の時刻と承認可能時刻を分けた。
- 6月3日の Neha の Evidence note は HRA-WHI-DIAG-EV-2024-001 v1.0。07・09・12 の引渡条件を記録し、面談証言と時刻で検証できる事実を区別。7月17日の結論も18人の証言を母集団の発生率には換算しない。
- 6月3日から6月14日まで、Nicholas と Paul Entwistle は Oliver の水曜の面談記録指導枠を守り、Practice の金曜の内部会は最後の20分だけ Oliver が出ることで調整した。

## Whitfield 支払記録の時刻照合と工程別集計

- Connor が許可済みの日本側支払履歴から、2024-04-08〜05-31 JST に受領し同期間に消込済みの40件を抽出。承認開始の対が欠ける2件を集計から外し、完全な38件（差戻しなし28件、あり10件）を採用。両群とも14工程の標準支払の範囲内。
- 期間は受領受付から消込完了まで。組にできる実作業区間を先に計上し、未作業の区間を滞留として重複なしで集計する。承認待ちは07・09・12の直前、資料が揃い当該承認者に回った時刻から、承認者がレビューを開始した時刻まで。承認そのものの作業、差戻し中の未作業、支払日までの待ちは区別する。
- 時刻は元の JST（`+09:00`）。集計は夜間・休日込みの経過時間（案件別の時間を加算、並行案件を暦の稼働時間に換算しない）。判定不能をゼロで補完しない。報告・会議・メールの日時は BST。
- 案件符号は WB-0401〜WB-0440。差戻しなしは0401〜0428、ありは0429〜0438、着手欠損で除外するのは0439・0440。抜粋3件は0417・0432・0439。
- 照合例の WB-0417 は2024-05-14 10:10–10:28 JSTに入力（18分）、同日10:35に費用責任者に回付、05-15 11:05にレビュー開始（待ち24時間30分）。入力終了から回付までの7分は承認待ちに含めない。
- 6月26日確定の HRA-WHI-DIAG-TIM-2024-001 v1.0 は38件合計で実作業76.0時間（うち03入力19.0時間）、滞留1,000.0時間（うち承認待ち610.0、その他390.0時間）。610.0 ÷ 1,000.0 = 61.0%で、受領から消込までの1,076.0時間を分母にしない。
- 承認待ちの内訳は07費用責任者340.0時間、09 Finance 220.0時間、12 銀行送金承認50.0時間。工程別時間表と整理後の工程図は、各待ち時間を対応する承認工程の直前に置く。表ではその承認工程の行に帰属させる。
- メール件名「Japan payment timestamps — cleared extract」。2024-06-05 10:46 BST Connor Atkinson → Nicholas（Cc Neha）。時刻抜粋 `Japan payment events - cleared extract.csv` を添付。抜粋は照合例3件のイベント列で、全38件の集計元は権限内の明細。

## Whitfield 入力速度仮説の改訂と診断報告

- Nicholas の説明案 HRA-WHI-DIAG-BRF-2024-002 は7月3日 v0.2。7月8日 11:10 BST の v0.3 は Elizabeth Hargreaves の赤字入り。入力主因という文を仮説に戻し、滞留を分母と明示し、現状担当者の責任と断定しないよう指摘。
- 7月17日 09:00–09:45 BST、Kenneth、Nicholas、Neha、Connor が診断会（Teams、英国・日本間）。Kenneth は07・09の引渡しから待ちを扱う方針に同意。12 の二重統制を維持し、Nicholas は Japan Finance と現行の引渡条件の担当を確認する。システム更新、金額試算、試行の設計と成果は今回の決定に含めない。
- Kenneth 向け投影資料は Nicholas の HRA-WHI-DIAG-BRF-2024-004 v1.0（7月17日）。同日の送付PDFはこの資料のスライドのみをそのまま出力し、診断会の合意は議事録と送信メールに残す。
- メール件名「Japan payments — diagnostic readout」。2024-07-17 11:26 BST Nicholas → Kenneth（Cc Neha、Connor）、`17 Jul - Japan payments diagnosis.pdf` を添付。14:08 BST Kenneth → Nicholas（同Cc）、同件名に Re: を付けて先信の対応箇所を引用し、次の段取りを確認（添付なし）。

## Marston の対象工場決定と顧客資料

- 2024-08-05 10:00 BST、Caroline Wood、Nicholas Hargreaves、Connor Atkinson が4候補から Trafford T2 と Warrington W1 を選定。同じ板紙 B420・箱仕様 S3 を扱い、投入と良品の重量を突合できることが条件。
- Rochdale は別仕様が中心、Preston は提出見本にシフト別投入重量がないため対象外。両工場とも根拠は選定時の資料目録と口頭説明で、現地訪問・実測はない。8週の当初報告日は9月30日。
- Marston 生産部門の現行標準は Caroline 発行 MCP-OPS-STD-2024-014 Rev 3（8月1日発効、8月6日に提供用出力）。切替・詰まり復旧の双方で初品3枚を照合し、班長承認後に良品に繰り入れ、切替と再始動のロスは別欄に記録。
- Caroline の6〜7月の材料費 CSV は購買重量 kg と純材料費 GBP。B420 は両工場とも6月 £0.62/kg、7月 £0.71/kg。B510 は別銘柄で、B420・S3 の歩留まり比較の対象外。
- 診断のメールは Caroline が `caroline@marston-carton.example`、Nicholas が `nicholas@holt-reeves.example`、Connor・Neha・Siobhan はそれぞれ `connor@holt-reeves.example`、`neha@holt-reeves.example`、`siobhan@holt-reeves.example`。
- 件名「Marston board costs and current work standard」、2024-08-06 10:16 BST Caroline → Nicholas（Cc Connor、Neha）。材料費 CSV と現行標準 PDF を実添付。

## Marston の面談延期と二工場での観察

- 当初の訪問は9月10日 Trafford、11日 Warrington。Trafford の引継ぎ担当が欠員を補い、Warrington は当番交代前に朝夕の班長を揃えられず、両班を見るため翌週17日 Trafford・18日 Warrington の後半枠へ変更。
- 件名「Marston shift interviews — change of dates」、2024-09-09 09:04 BST Caroline → Nicholas（Cc Neha）が変更を依頼。10:02 BST Nicholas → Caroline（Cc Neha）が Re: を付け、日勤だけなら可能との記述を引用して新しい訪問枠と報告日を返信。両通とも添付なし。
- 面談後の記録照合・経済性レビューと配布前確認の時間を確保するため、9月30日の枠は Caroline との途中確認に転用。最終報告を10月7日へ1週移し、診断は8週予定に対して9週。対象は同じ2工場。
- Neha と Oliver が9月17・18日に両班長と面談。Trafford T2 は初品3枚の照合をしているとの説明だったが、17日14:26 BST の一例で復旧直後に良品へ流れ、再始動分が先のセットアップ欄へ合算された。
- Warrington W1 は18日15:04 BST の一例で保留・照合・班長承認・ロス別記を確認。訪問時の各1例は9月の定性証拠であり、7月の集計にも順守率の推定にも使わない。Neha の照合記録は HRA-MAR-COST-EV-2024-001 v1.0。

## Marston の価格差と歩留まり比較

- Connor の HRA-MAR-COST-YLD-2024-001 v1.0 は7月の B420・S3 の比較可能な各12ラン。両工場の投入各30,000 kgに対し、良品は Trafford 26,400 kg（88.0%）、Warrington 27,600 kg（92.0%）。重複投入票や別銘柄は除外。
- 各工場のロスは切替／再始動／その他の順に Trafford 1,020／780／1,800 kg、Warrington 600／480／1,320 kg。現場記録で分類を照合し、同一の重量は一つの区分だけに入れる。
- 標準統一で確かめる機会量は切替差420 kg＋再始動差300 kg＝720 kg、対 Trafford 投入30,000 kgで2.4ポイント（88.0%から推定90.4%）。その他差480 kg＝1.6ポイントは推定に含めない。
- 購買単価差 £0.09/kg の影響例は固定30,000 kg当たり £2,700。重量比の改善余地から価格の影響を分離し、720 kgを月間・年間の削減実績や購入減とみなさない。

## Marston の給紙機更新の審査と標準統一の提言

- Deepa の HRA-MAR-COST-CAP-2024-001 v1.0 は Trafford T2 給紙機のみ。初期費用は本体 £326,000＋据付 £38,000＋立上げ検証 £20,000＝£384,000。
- 8月6日、Carolineが材料費抜粋を送ったメール本文に、設備対象の通過量を生産記録から併記した。6〜7月のCSVは同じ価格契約で抽出した2工場の購入行だけを含む。T2の全契約の購入量や、給紙機を通った全仕様のB420投入量を示すものではない。Trafford T2 の生産払出・戻入台帳から、給紙機を通ったB420の正味投入（戻入・再投入の重複を除く）を抽出する。2023年8–10月952,000、11月–2024年1月1,067,000、2–4月987,000、5–7月1,012,000 kg、計4,018,000 kg。翌年も同程度に稼働する場合の試算として十万kg単位に丸めて年4,000,000 kgを使う。
- 年間総便益は、標準統一と重複する分を外した材料 £49,600（年間対象4,000,000 kg × 設備で追加回収2.0% × 固定単価 £0.62/kg）＋外注・時間外の回避 £23,400＝£73,000。7月の720 kgの年換算は足さない。
- 年維持費 £13,000 を控除し年純便益 £60,000、単純回収6.4年。6年に必要な純便益は年 £64,000。総便益のみ年 £12,000 下振れした試算では純便益 £48,000、8.0年。
- HRA-MAR-COST-BRF-2024-003 は9月25日 Siobhan の v0.2（総便益で5.3年を提示）、翌26日10:23 BST の v0.3 は Nicholas の赤字。元を残し純便益と下振れの試算を確認して設備判断を保留。
- 10月2日 Siobhan・Neha と Caroline の班長候補が、両工場で共通の初品承認時刻・投入重量・良品重量・切替／再始動ロスを各シフトで記録する4週間の案を机上確認。10月4日 Elizabeth はこの条件付き提言の客先説明を了承。
- 10月7日10:00〜10:45 BST、Caroline、Nicholas、Siobhan、Connor が最終報告会。投影版は Siobhan の HRA-MAR-COST-BRF-2024-007 v1.0。Caroline が班長を指名してから4週間の開始日を決め、設備見積りの次段階には進まない。
- 件名「Marston cost diagnosis — readout and next steps」、2024-10-07 12:07 BST Nicholas → Caroline（Cc Siobhan、Connor）。回覧PDFを実添付し、10月11日までに両工場の班長名を求める。報告会当日は班長指名と試行開始日が未確定。

## Whitfield 日本事業の年換算見込の照合と訂正

- 積算の数量は Japan Finance の2023年7月〜2024年6月の締め済み四半期集計。通常確認 AP-CHECK 年16,000件、独立した確認連絡 AP-CALL 年3,000件、例外書類取りまとめ EXC-PACK 年2,000件、承認済みの残業割増 OT-PREM 年1,000時間。
- 旧試算 HRA-WHI-DIAG-EST-2024-001 v0.3 の元行は AP model!D12/D13/D14、Overtime!D8、Finance model!D11 の順（保管ブックの Original estimate 7〜11行）。D12・D13 は各7.5分・30分、D14 と Finance model!D11 は各30分の削減仮定に作業価値 JPY 4,000/時を掛ける。Overtime!D8 は労務の基礎単価を含めず、独立した割増部分 JPY 4,000/時の全1,000時間を回避可能と仮定。
- 2024-10-15 09:00〜09:45 BST、Nicholas・Connor が旧年額 JPY 26m を照合。部署・名称で突合した初回は漏れたが、AP model!D14 と Finance model!D11 は同じ EXC-PACK の対象期間・2,000件・30分で、AP がまとめた同じ束を Finance が受けるだけと確認した。AP側を残し Finance側の JPY 4m を控除する。
- 10月15日に AP の準備記録と Finance 側の受領控えから照合した例は EP-184・EP-219・EP-267 の3束。準備作業と受領の区別を確かめるための例で、年2,000件は四半期集計の値。
- 訂正内訳は HRA-WHI-DIAG-REC-2024-001 v1.0（10月15日）。年 JPY 8m＋6m＋4m＝18m は再配分可能な作業余力の評価、4m は独立した残業割増回避の見込み、計 JPY 22m は安定運用時の年換算。実績、人員削減額、初年度の金額として使わない。
- 件名「Basis for the Japan savings figure」は10月8日09:12 BST Kenneth → Nicholas（Cc Connor、添付なし）。Japan Finance の部内説明に載せる前に旧年 JPY 26m の前提を尋ねた。
- 件名「Correction to the Japan savings estimate」は10月15日13:42 BST Nicholas → Kenneth（Cc Connor、Neha）。訂正説明 HRA-WHI-DIAG-NTE-2024-001 v1.0 の PDF を実添付し、部内説明の差し替えを依頼した。
- 10月16日09:07 BST Kenneth → Nicholas（同Cc）が「Re: Correction to the Japan savings estimate」で先信を引用し、部内説明と自身の説明メモの差し替え、一時費用と時期の説明を依頼（添付なし）。10月21日09:00 BST、Kenneth・Nicholas・Connor が両資料の差し替えを確認。

## Whitfield の段階導入と費用の見積り

- 2024-11-13、Neha が Nicholas・Siobhan・Connor と同時導入案を2例で机上検討。07の費用負担情報欠落は AP、09の例外解消証跡欠落は Japan Finance に戻す。07を先行し、09への引渡しには07の承認と例外解消の記録を要する。12の Treasury の二重確認は維持する。
- 初期費用の見積り HRA-WHI-DIAG-CST-2024-001 v0.2（Connor、12月4日）。着手承認を起点とした M1＝最初の月。設計・統制確認3m（M1）、設定・権限検証7m（M2）、教育・代替要員5m（M4）、安定化支援3m（M7）、計 JPY 18m。
- 2025-01-06 09:00 GMT、Kenneth・Nicholas・Neha・Siobhan が着手条件を確認。Kenneth は07→09の証跡と現行経路へ戻す条件の提示を求め、顧客側の担当指名と着手日は持ち帰った。

## Whitfield 実行案の初年度表示と Elizabeth の審査

- 内部実行案 HRA-WHI-DIAG-BRF-2025-001 は Nicholas の1月10日 v0.3、Elizabeth の1月13日11:26 GMT 赤字入り v0.4、Nicholas の1月20日 v1.0。回答 HRA-WHI-DIAG-REV-2025-001 v1.0 と書き込み用 PDF は v1.0 のスライド番号で参照する。
- v0.3 の3枚目は「First 12 months — JPY 22m savings」。Elizabeth の指摘で v1.0 は初年度額を未算定とし、3枚目で年換算 JPY 22m の内訳、4枚目で条件付き一時費用 JPY 18m、5枚目で承認された着手から効果実現まで9か月の計画値、6枚目で顧客説明の審査と着手判断を分けた。
- 初年度実績の判定には着手日、着手前4週の基準候補、比較対象件数、導入後の観測期間・作業時間・承認済み割増支出が要る。承認日と実績は未確定で、9か月から初年度額を機械的に按分しない。
- 件名「Papers for the implementation review」、2025-01-20 09:16 GMT Nicholas → Elizabeth（Cc Connor、Neha、Siobhan）。指摘への回答 DOCX を実添付し、書き込み用 PDF は会議室で手渡す。
- 2025-01-20 10:00〜10:45 GMT、Elizabeth・Nicholas・Connor・Neha・Siobhan の審査で、Elizabeth が修正後の顧客説明方針を了承。顧客側の着手承認・担当指名・基準期間が揃うまで開始日は保留。
- 件名「Before we date the Japan changes」、1月20日14:12 GMT Nicholas → Kenneth（Cc Neha、Siobhan、添付なし）。顧客側の担当指名と着手前4週の記録を揃えられる時期を照会。

## Pioneer の仕入先選定と全社再交渉の旧案

- 2025-04-07 14:00 BST、Meera Kulkarni・Nicholas Hargreaves・Connor Atkinson が開始会議。Meera は診断を取引上位12社に限定し、42社の一斉再交渉案（HRA-PIO-BUY-BRF-2025-001 v0.2）を見送った。
- 2025-01-01〜03-31に計上した税抜 USD の請求と貸方を仕入先IDで合算する。純仕入額の降順、同額はID昇順。母集団42社のうち1〜12位が診断対象、13〜42位は母集団に残す。
- S042 の別表示名2件の請求 USD 121,000（AP-48106）と USD 78,000（AP-49271）に貸方 USD 9,000（AP-49308）を反映すると11位 USD 190,000。12位 S018 は AP-48962 の USD 186,400、13位 S021 は AP-49115 の USD 182,900。
- 4月7日は仕入先IDによる暫定順位を使用し、4月9日の名寄せと4月11日の確定表 HRA-PIO-BUY-SEL-2025-001 v1.0 でこの順位を確認した。取引明細CSVは境界と別名義の抜粋であり、42社を数える元は Q1 全明細。

## Pioneer の現行例外要領と緊急申請の照会

- 現行要領は Meera 発行の PTD-BUY-EXC-2025-001 Rev 2、2025-01-06 発効。理由・必要日・数量・依頼元・根拠を記入し、緊急も Buying の判断と時刻を残してから発注する。需要初認時刻の照合や7月の先行共有票は現行の必須手順に含まれない。
- Meera は `meera@pioneer-trade.example`、Nicholas、Neha、Connor、Paul、Oliver はそれぞれ `nicholas@holt-reeves.example`、`neha@holt-reeves.example`、`connor@holt-reeves.example`、`paul@holt-reeves.example`、`oliver@holt-reeves.example`。
- 「The procedure Buying uses today」、2025-04-09 13:40 BST、Meera → Nicholas（Cc Neha）。現行要領 `Buying exception procedure Rev 2.pdf` を実添付。
- 例外は2025-04-01〜06-30に受付、全仕入先横断で一意の申請IDを数える。93件のうち申請時に Urgent が37件、非緊急が56件。再送は同一IDに束ね、時刻は Pioneer の現地表示 EDT を使用。
- 需要初認は数量と必要日が確認できる最初の証跡。通常手配の基準は必要日の前営業日15:00 EDT。締切前に需要が判明し、Buying への初回共有が締切後だと確認できたものを計画遅れ、締切後の新規・増量を突発需要、発注済み分の供給変更を供給側変更、根拠が足りないものを証拠不足とする。
- 7月8日の暫定内訳は計画遅れ22、突発需要8、供給側変更4、保留3。7月10日の照会回答を反映した確定内訳は23、8、4、証拠不足2（合計37）、明細は HRA-PIO-BUY-EXC-2025-001 v1.0。非緊急56件の原因内訳は集計していない。
- EX-052 は申請理由「stock needed today」、6月11日08:42 EDTの申請が Buying への初回共有。6月10日14:20 EDTに補充記録 RP-6118 で240ケース・必要日6月11日が揃い、前営業日15:00の締切より40分前と確認できたので、保留から計画遅れに移す。
- EX-077 は申請理由「same-day top-up」、6月24日08:31 EDTに申請。08:13 EDTの転送より前の数量確定時刻が取れず、証拠不足。もう1件の EX-088 は必要日が口頭で変わり原記録から確定時刻を復元できず、証拠不足。
- 「Two requests with dates I cannot place」、2025-07-09 13:23 BST Neha → Meera（Cc Nicholas）。2025-07-10 14:18 BST Meera → Neha（Cc Nicholas）が「Re: Two requests with dates I cannot place」で両件の問いを引用し、EX-052 の数量・必要日と EX-077 の転送元の欠落を回答。両通とも添付なし。

## Pioneer の需要共有案と Meera の判断

- HRA-PIO-BUY-BRF-2025-005 は Nicholas の7月11日 v0.4、同日13:18 BSTの Elizabeth 赤字入り v0.5、Nicholas の7月16日 v1.0。曖昧な「late demand」を v1.0 で「Known before cut-off, shared late」に替え、23・8・4・2の分母37を示す。7月16日配布PDFは v1.0 と同じ版。
- 7月15日11:00 BST、Nicholas・Neha・Siobhan が EX-052 と EX-077 で机上確認。提案は依頼元の数量・必要日・需要初認時刻を前営業日15:00 EDTまでに Buying へ渡すこと。締切後の突発需要と供給側変更には現行例外経路を使い、時刻不明は Buying に確認する。
- 「Papers for the buying discussion」、2025-07-16 13:29 BST、Nicholas → Meera（Cc Neha、Connor）。v1.0 の `16 Jul - Buying diagnosis.pdf` と別添集計 `15 Jul - Coverage and urgent breakdown.xlsx` を実添付。
- 2025-07-16 14:00〜14:40 BST、Meera・Nicholas・Neha・Connor。Meera は4月の全社再交渉見送りと12社の診断範囲を維持し、需要共有の詰めを先行することに同意。Meera が Buying の窓口を指名し、Neha が共有票を詰める。開始日と窓口名は未確定。
- 23件は当時の証跡で需要の共有が遅かった件数。先行共有で回避できる件数、削減額、運用後の実績はこの診断では測っていない。

## Whitfield の2部門試行の着手と引渡し

- 2025-07-17 09:00 BST、Kenneth、Nicholas、Neha、Siobhan。通常国内仕入先支払の Components・Packaging の2費用負担部門を選び、8月15日に正副担当と権限を確認できれば18日から07側を開始と決定。給与・税金・緊急手動送金は対象外。
- 8月6日 Manchester の説明会は Nicholas・Neha・Siobhan と日本側の AP・費用責任者・Japan Finance。Nicholas は10:34 BSTに白板を撮影。8月15日に Packaging の07代理を含め、両部門の07側が準備済みと確認。
- Japan Finance 発行・Kenneth 承認の試行手順 WCL-JP-FIN-PAY-2025-001 v1.0 は8月11日付。8月18日は07側を開始し、8月22日09:00 BSTの Kenneth・Nicholas・Neha・Siobhan の証跡確認を経て、25日以降に初回06を通る試行案件から09側を適用。進行中は初回の経路で完結させる。
- AP は請求書・照合根拠・費用負担先を揃え06で07へ回し、不備を引き取る。08の Japan Finance は07承認と該当する例外解消証跡を確認して09に渡す。09の不足は08が引き取り AP などに訂正を求める。再回付は別に記録し、12の Treasury 二重確認は WCL-JP-FIN-PAY-2024-001 v1.0 どおり。
- 件名「Desk instructions for 18 August」、2025-08-11 10:26 BST Kenneth → Nicholas（Cc Neha、Siobhan）。8月11日の試行手順PDFを実添付。

## Whitfield の試行前後の観測窓と保留案件

- 初回適格回付06の日付（JST）で区分。基準は2025-07-21〜08-17、試行は08-18〜09-14、両端の日を含む。試行には07側のみの立上げ週も含む。両群の追跡を10月1日17:00 JSTで凍結し、組入れ終了後の09も締めまでなら使う。共通締めのため組入れ日ごとの追跡可能期間は異なる。
- 起点は資料が揃った時点の最初の06、終点は承認済みを記録した09。経過は時刻差÷24時間（休日・夜間・差戻し中も含む）。再回付、請求書受信、承認着手、12・13・14の日時は両端の代用にしない。
- 67候補は基準33、試行34。締めまでに未承認の基準2／試行3、両端の時刻が揃わない基準1／試行1は平均から除外。閉じた保留は基準4／試行3で算入し、合計60件の内数。保留は処理手順上は承認待ち行列から外しても、算入する案件の経過時計は止めない。
- Connor の HRA-WHI-DIAG-PLT-2025-001 v1.0（10月3日）。基準は Components 15件96日、Packaging 15件90日。試行は Components 15件60日、Packaging 15件54日。合計186日÷30件＝6.2日、114日÷30件＝3.8日（小数1桁）。完了案件の記述比較であり、未承認は別数、追加3部門の計測は未実施。
- 基準の Components は WP-B01〜B15 と B31・B33、Packaging は B16〜B30 と B32。試行の Components は WP-P01〜P15 と P31・P34、Packaging は P16〜P30 と P32・P33。各群01〜30が算入、閉じた保留は基準 B01・B04・B18・B23、試行 P01・P06・P24。
- 抜粋の完了例（以下 JST）は B01 07-23 09:00→07-29 15:00、B16 07-29 09:00→08-04 15:00、P01 08-18 09:00→08-22 15:00、P16 08-27 09:00→09-01 09:00。B16・P16 は保留なし。
- B01 は07から AP への差戻しで、費用負担先の訂正控えを照合。P01 のログは「Coding query」、8月20日に AP へ戻し、費用負担先根拠の訂正を確認して21日に再回付。P01 の4.25日には差戻し中も含め、08-22の09承認で終える。
- 締め時未承認は B31（AP、費用負担先の再確認）、B32（08、例外証跡待ち）、P31（AP、費用負担先の確定）、P32（08、例外解消証跡）、P33（08、07主担当不在時に当該案件を処理できる代理を確認中）。
- B33 は AP の日報で8月12日の初回06を確認できるが時刻がない。P34 は Finance の別控えで09承認済みと分かるが時刻がない。どちらも候補群への所属は確認済みで、日付や更新時刻から時刻を補わない。
- 許可済み抜粋は B01・B16・B31〜B33、P01・P16・P31〜P34 の11案件。列は Case ID、Cohort、Department、Event、Event time、Hold reason。Cohort は Baseline／Pilot、JST は +09:00、時刻欠損と未発生を区別し、未発生の承認イベントは作らない。
- 件名「Cleared pilot event extract」、2025-10-01 11:37 BST Kenneth → Connor（Cc Nicholas、Neha）。11案件の CSV を実添付。元の記録は権限付きの VDI 内。許可済み抜粋と分析用に匿名化した時刻明細は顧客・案件チーム限り。

## Whitfield の5部門への試行範囲変更

- 決裁スライド HRA-WHI-DIAG-BRF-2025-007 は10月3日 Nicholas の v0.3、10月6日 Elizabeth の赤字 v0.4、10月8日 Nicholas の顧客向け v1.0。赤字は2部門の観測、完了件数と保留・欠測の扱い、追加3部門で必要な準備を分けるよう求めた。配布PDFは v1.0 の表示面そのまま。
- 2025-10-09 09:00〜09:40 BST、Kenneth・Nicholas・Neha・Connor・Siobhan。既存 Components・Packaging を維持し、Tooling・Maintenance・Facilities を追加する承認。Siobhan と Japan Finance が10月17日までに部門別の正副担当・権限・証跡の引取を確認し、確認済みの追加部門のみ20日から適用する。未達の部門は従来経路を続ける。
- WCL-JP-FIN-SCA-2025-001 の基準は WCL-JP-FIN-PAY-2025-001 v1.0。Kenneth Townsend（CFO）と Elizabeth Hargreaves（Partner）が10月9日に署名。条件付き発効は10月20日。手順の配布版は WCL-JP-FIN-PAY-2025-002 v1.0（10月8日付、同じ発効条件）。次契約や追加費用は今回の承認対象外。
- 件名「Papers for the payment pilot decision」、2025-10-08 15:18 BST Nicholas → Kenneth（Cc Neha、Siobhan）。配布PDFと Connor の集計 XLSX を別々に実添付。
- 件名「Re: Papers for the payment pilot decision」、2025-10-09 10:28 BST Kenneth → Nicholas（Cc Elizabeth、Neha、Siobhan）。前日の依頼に返信し、決裁依頼を引用して対象と条件を明記。添付なし。
- 件名「Signed change and desk copy」、2025-10-09 14:24 BST Nicholas → Kenneth（Cc Elizabeth、Neha、Siobhan）。署名済みスキャンと担当者向け手順PDFを実添付。

## Pioneer の中間確認の範囲と取引条件

- 2025-10-13 14:00 BST、Meera・Nicholas・Deepa が中間確認の対象を確定。4月の診断対象12社のうち S018・S042・S036・S011・S008 の各1条件・各1品目。Q4（2025-10-01〜12-31）の受領と紐づく返品を取り、2026-01-12までの計上を締めとする。
- 率の分母は5条件の Q4 実購入純数量を10月の税抜 USD 基準単価で評価した USD 1,000,000。10月の条件・移行時期の見込を同じ数量に当てた比較で、全社、通年、別品目、運賃、税、需要共有案の効果は含めない。
- Buying 保管の PTD-BUY-TRM-2025-001 Rev. 1 は Meera 発行、2025-10-30。条件行 T1〜T5 は順に S018（shipping labels）、S042（sealing tape）、S036（protective sleeves）、S011（bin liners）、S008（packing dispensers）。S036 の切替前を含め各行の根拠は10〜12月の取引に対応する。
- T1 / S018：基準 USD 20.00／case。Q4に12,000 net cases以上なら対象全量 USD 18.40、未達なら USD 19.60。6件各1,700 casesを受領し、元行に紐づけた返品200 casesを USD 19.60 で控除。10,000 net casesに USD 19.60 が適用され、追加の精算なし。
- T2 / S042：基準 USD 20.00／case。7,000 net cases以上なら対象全量 USD 18.00、未達なら USD 20.00。10 cases入り pack を5件各150 packs、USD 180／packで仮請求し、Q4の7,500 casesで達成したため期末調整なし。
- T3 / S036：基準 USD 20.00／case。最低数量なし。12月1日以降の受領分に USD 18.00、以前は USD 20.00。各1,250 cases×5件を境界の両側に受領。11月28日受領・12月2日計上の行は USD 20.00、12月1日受領の行は USD 18.00。
- T4 / S011：基準 USD 20.00／case、書面価格 USD 19.50。5件各1,000 casesを USD 19.50 で計上。数量しきい値なし。10月試算で見込んだ追加 USD 1.10／case 相当の商業貸方は、別承認が必要で、締め時点で計上なし。
- T5 / S008：基準 USD 30.00／unit、固定 USD 27.80。最低数量なし。5件各2,000 unitsに同単価を適用した。

## Pioneer の購入抜粋と差額の照会

- 1月13日に受領した Q4 抜粋は5条件の対象全32行（T1〜T5順に7・5・10・5・5）。T1 貸方行は1件、符号付き数量と明細額を使う。他の行は請求行で、数量・単価を相殺せず保持する。
- S018 返品の原伝票は AP-62114、貸方は AP-62851（−200 cases、−USD 3,920）。S036 の境界例は AP-62418（11月28日受領・12月2日計上）と AP-62431（12月1日受領）。S042 の換算例は AP-61972（150 packs、USD 27,000）。
- 「The terms Buying has on file」（10月30日14:26 GMT、Meera → Nicholas、Cc Deepa）は条件書PDFを実添付。「The cleared Q4 purchase lines」（1月13日13:24 GMT、Meera → Deepa、Cc Nicholas）は Q4 CSV を実添付。いずれも独立した送付。
- 「Three checks before Wednesday」は1月14日14:14 GMT、Nicholas → Meera（Cc Deepa）。返品・受領日・追加貸方の照会表を実添付し、1月16日までの回答を依頼。
- 「Re: Three checks before Wednesday」は1月15日14:34 GMT、Meera → Nicholas（Cc Deepa）。14日の3問を引用して T1 の返品と T3 の受領日を確認。T4 の承認も計上も証拠なしと回答。返信に新規添付なし。
- Deepa は `deepa@holt-reeves.example`。Meera と Nicholas のアドレスは「Pioneer の現行例外要領と緊急申請の照会」の記録を使う。

## Pioneer の差額表示の改訂と1月中間確認

- 10月モデルの計画数量を使った基準額 USD 1,060,000、見込 USD 86,000は10月の作業表の数値。1月は条件達成時単価と計画の切替割合を Q4 の実購入純数量に当て直して比較する。
- 1月の比較では S018 の条件達成単価を実購入10,000 casesに当てる。S036 は実購入12,500 casesの80%（10,000）を切替後、2,500を従前価格と置く。S011 は書面単価に加えて USD 5,500の追加貸方を見込む。
- 基準額／見込削減／実現削減（税抜 USD）は T1 が200,000／16,000／4,000、T2 が150,000／15,000／15,000、T3 が250,000／20,000／12,500、T4 が100,000／8,000／2,500、T5 が300,000／22,000／22,000。
- HRA-PIO-BUY-SAV-2026-001 v1.0（1月16日、Deepa）の合計は見込 USD 81,000（8.1%）、実績 USD 56,000（5.6%）。差 USD 25,000（2.50ポイント）は数量未達 USD 12,000（1.20）、受領時期 USD 7,500（0.75）、要確認 USD 5,500（0.55）。
- T1 の未達分は実購入10,000 cases × (USD 19.60 − USD 18.40)。T3 の時期差は (計画10,000 − 実績6,250) cases × USD 2。T4 の USD 5,500は見込と計上実績の既知残差で、追加貸方そのものの確定額は空欄。
- HRA-PIO-BUY-BRF-2026-001 は Nicholas の1月16日 v0.3 と1月20日 v1.0。Elizabeth は1月16日に「Discounts lost」を指摘。v1.0 では取引条件どおりの価格適用と、しきい値を満たさなかったことによる見込との差を区別する。
- 「Papers for the savings checkpoint」、1月21日10:14 GMT、Nicholas → Meera（Cc Deepa）。v1.0 配布PDF `21 Jan - Q4 savings review.pdf` と別添集計表 `20 Jan - Q4 bridge for Buying.xlsx` の2件を実添付。
- 1月21日14:00〜14:45 GMT、Meera・Nicholas・Deepa。中間値5.6%と差の3区分を確認。Meera は T4 の追加貸方の承認経路と伝票を1月28日までに確認し、Deepa は証拠が揃うまで中間値を据え置く。

## Whitfield 日本事業の次契約の依頼と Finance への絞り込み

- WCL-JP-FIN-REQ-2026-001 v1.0（2026-04-13、Kenneth）の候補は Japan Finance の支払統制と Sales の受注例外。決裁希望日は7月20日、依頼時点の金額・期間は未定。
- 4月13日10:00〜10:40 BST、Elizabeth・Nicholas。既存の引渡し証跡と担当を確認できる Finance だけを提案し、Sales は対象外。候補併記案 HRA-WHI-DIAG-BRF-2026-001 v0.1（4月13日）は社内旧案、v0.2（4月17日）は Finance のみ。
- スレッド「Two areas for the next engagement」1. 4月13日08:46 BST Kenneth → Nicholas（Cc Elizabeth、依頼PDF実添付）。2. 同日12:08 BST Nicholas → Kenneth（Cc Elizabeth）「Re: Two areas for the next engagement」で1を引用し、Finance に絞ると回答。返信の添付なし。

## Whitfield Japan Finance Phase 1 の納入条件、工程と決裁

- 検討・契約範囲は Components・Packaging・Tooling・Maintenance・Facilities の通常国内仕入先支払。2025年の条件付き拡大承認は追加3部門の移行完了を意味しない。Treasury の12の二重確認を維持し、給与、税金、緊急手動送金、Sales を除外。
- 6月8日09:00〜09:35 BST、Kenneth・Nicholas・Siobhan・Neha。Kenneth が7月24日までに Japan Finance から各部門の正副担当、両者の07承認処理権限と証跡受領の確認、許可済み週次CSVを手配。確認を満たさない部門は経路を変更せず従来運用を続ける。
- WCL-JP-FIN-AGR-2026-001 v1.0 第2条の納入物は (a) 5部門の07・08・09の担当・権限・証跡・差戻しを記した引渡しカード、(b) 許可済み週次CSVを手動で取り込む滞留表（既存5部門、初回適格06を起点、再回付は別記）、(c) Japan Finance への移管パック。ライブ連携、過年度の再処理、新規部門と新規自動化は含まない。
- 契約コメント HRA-WHI-DIAG-REV-2026-001 は6月17日 Nicholas v0.3、6月19日 Joanne の赤字 v0.4。第4条は新規作業の範囲・費用・日程への影響を両社権限者が書面承認してから着手。第5条は W12 に5枚の引渡しカード、週次CSVから照合できる滞留表、移管パックの3納入物を Kenneth が確認して書面受入。
- HRA-WHI-DIAG-PLN-2026-001 v1.0（7月10日、Connor）の人日×円/人日は Nicholas 18×400,000、Siobhan 48×350,000、Neha 30×300,000、Connor 28×250,000、Elizabeth 7×400,000。計131人日、JPY 42,800,000 税別。通常の訂正用の別料金枠は置かない。
- 12週は W1開始 7月27日、W12終了 10月16日。確認点は W2 8月7日（記録源）、W6 9月4日（カード案と滞留表初版）、W10 10月2日（確認事項の整理）、W12 10月16日（移管と受入）。8月25日時点で W6 以降は予定。
- HRA-WHI-DIAG-BRF-2026-005 v1.0（7月13日、Nicholas）は決裁用の PPTX と同一表示面の配布PDF。7月13日11:04 BST「Papers for the 20 July decision」は Nicholas → Kenneth（Cc Elizabeth、Siobhan）。配布PDFと PLN v1.0 XLSX の2点を実添付。
- 7月20日09:30〜10:15 BST、Kenneth・Elizabeth・Nicholas・Siobhan・Joanne。Finance 限定の12週、JPY 42.8m 税別を承認。着手・W6設計確認・W12書面受入で30%・40%・30%（JPY 12.84m・17.12m・12.84m）。
- 7月20日発効の上記合意書に Kenneth Townsend（Whitfield CFO）と Elizabeth Hargreaves（Holt Partner）が同日署名。7月20日14:51 BST「Signed Japan Finance agreement」は Nicholas → Kenneth（Cc Elizabeth、Joanne、Siobhan）、同日付の署名済みスキャンPDFを実添付。

## Whitfield Japan Finance Phase 1 の8月追加要求と保留

- 2026-08-12 に顧客側作業会で7件受領。Connor の HRA-WHI-DIAG-CHG-2026-001 は8月19日 v0.2（01・02の条項照合待ち）、8月24日 v0.3（Joanne の8月21日の照合を反映）。基準は WCL-JP-FIN-AGR-2026-001 v1.0。
- CH-01「Return reason on the hand-off card」は既存差戻し理由欄への追記、2(a)、Siobhan。CH-02「Department filter in the weekly sheet」は既存5部門の手動滞留表に部門フィルターを付ける、2(b)、Connor。両方とも既存範囲で追加料金 JPY 0。
- CH-03「Daily dashboard feed」JPY 1,400,000（日次自動接続）。CH-04「2025 queue backfill」JPY 1,250,000（前年分の滞留再構成）。CH-05「Add Warehouse」JPY 950,000（6番目の部門）。
- CH-06「Read invoice references by OCR」JPY 1,100,000（請求書参照の自動読取）。CH-07「Sales credit holds」JPY 1,500,000（販売の与信保留）。03〜07はすべて追加要求で第4条の書面承認待ち、税別小計 JPY 6,200,000。
- 8月25日09:00〜09:40 BST、Nicholas・Connor・Joanne・Elizabeth。01〜02を既存作業へ、03〜07は着手せず保留。契約は JPY 42.8m・12週のまま、Joanne が書面変更の窓口、Nicholas が顧客への回答担当。
- 8月25日13:18 BST「Five requests held for written approval」は Nicholas → Kenneth（Cc Joanne、Elizabeth、Siobhan）。顧客用判定 HRA-WHI-DIAG-NTE-2026-002 v1.0 のPDFを実添付し、進めたい項目があれば優先順位を求める。
- Holt 側メールは `elizabeth@holt-reeves.example`、`siobhan@holt-reeves.example`、`joanne@holt-reeves.example`、`paul@holt-reeves.example` を使用。

## Pioneer の6月・8月の発注遅延と8月の削減実績

- 発注の対象は前年に選んだ12社への2拠点の発注。Pioneer の発注登録の対象月（承認期限日 EDT が属する2026年6月1〜30日／8月1〜31日）で切り、9月4日に比較を確定。2025年の例外93件や需要初認・共有時刻とは別の観測。
- 発注は PO ごとの対仕入先初回送信。期限はその送信前に有効だった最後の承認済み期限。EDT（UTC−04:00）で送信＞期限を遅延、同時刻は期限内。日付だけで同日の前後が確かめられない行は Review とし、時刻を補わない。
- 6月は原行416、重複再送5と初回送信前取消5を Exclude、時刻要照会6を Review。判定済み400＝期限内364＋遅延36で9%。8月は原行438、再送7・取消5を Exclude、時刻要照会6を Review。判定済み420＝期限内399＋遅延21で5%（4ポイント低下）。
- 8月の削減は対象12社のうち条件を確認済みの5購買群。8月1〜31日の受領と紐づく返品を9月4日計上締めで照合。実購入純数量を各群の承認済み比較基準単価で評価し、税・運賃を除いた USD 800,000 に対し、確認済み純仕入 USD 752,000、実績差 USD 48,000（6.0%）。
- 5購買群の基準／確認済み純仕入（税抜 USD）は S018 180,000／168,000、S042 160,000／152,000、S008 140,000／133,000、S036の照合済み範囲 200,000／187,000、S011の照合済み範囲 120,000／112,000。要照会行との明細重複なし。
- S036 の別受領群は8月に適用する承認済み条件書版が未確認。S011 の別受領群は8月分貸方の承認と Finance の転記を要確認。両群は差額空欄で確定集計の分子・分母から外す。1月の中間5.6%と S011 の USD 5,500 の既知残差は当時の集計のまま。
- HRA-PIO-BUY-BRF-2026-003 は9月7日 v0.2（Nicholas）、9日 v0.3（Elizabeth の赤字）、18日 v1.0（Nicholas、報告会用）。6.0%と9%→5%を分けて示し、指標間の因果は認定しない。顧客報告 HRA-PIO-BUY-NTE-2026-001 v1.0 は同日付の別文書。

## Pioneer の発注明細による通し確認と Buying への引継ぎ

- 8月登録の抜粋14行は判定済み10（期限内8、遅延2）、除外2（送信前取消1、再送1）、要照会2。HRA-PIO-BUY-MCK-2026-001 は9月8日 v0.3（PO-84255 を誤って期限内として2/11）、9月17日 v1.0（Review に訂正し2/10）。
- 注記図と手順に使う抜粋冒頭は PO-84217（8月18日15:08送信／同日15:00期限）、PO-84241（8月19日15:00／同日15:00）、PO-84255（8月20日の日付のみ／同日15:00）。時刻はすべて EDT。PO-84263 は送信前取消、PO-84279 は初回のみ算入（期限内）、再送行は除外。
- 9月14日 14:00〜14:30 BST、Nicholas・Neha・Deepa が8月データで通し確認。Neha が日付だけの PO-84255 の期限内扱いを指摘、Deepa が未確認の価格差は空欄と確認。手順 HRA-PIO-BUY-EV-2026-002 は9月10日 v0.4 から16日 v1.0 へ改訂。
- 9月18日 14:00〜14:45 BST、Meera・Nicholas・Neha・Deepa。Meera が Buying の点検責任を持ち、9月分の初回確認を10月7日に設定。送信履歴と S036 の条件書は Buying、S011 の承認は Buying・転記は Finance に照会する。
- 「Leave Buying something we can rerun」8月26日13:22 BST、Meera → Nicholas（Cc Neha、Deepa）、添付なし。独立した依頼。
- 「August dispatch rows for the handover」9月3日13:22 BST、Meera → Connor（Cc Nicholas、Neha）、August - Order dispatch extract.csv を実添付。独立した送付。
- 「Can Buying trace these two August lines」9月11日13:11 BST、Deepa → Meera（Cc Nicholas）、10 Sep - August price evidence requests.xlsx を実添付。9月15日14:18 BST「Re: Can Buying trace these two August lines」、Meera → Deepa（Cc Nicholas）が元の問いを引用、新規添付なし。
- 「Final results and the Buying checks」9月18日15:48 BST、Nicholas → Meera（Cc Neha、Deepa）。独立した送付で、確定報告PDF、発注明細CSV、確定の点検XLSX・手順DOCX・画面注記PNGの5点を実添付。

## Denton の月次締め比較の境界と日程

- 1月22日、Angela Wilkins が日程 DPF-FIN-CAL-2026-001 v1.0 を発行。1月26日に Angela・Nicholas・Connor が D1 を月末後の第1営業日、終点を Angela の締めパック承認日（当日を含む）と決めた。
- Denton の時刻は GMT。土日と England and Wales の祝日を除く。証憑の当日照合枠は15:00、パック回付締切は11:00、Angela の当日承認枠は15:00。
- 従来の2025年12月締めは2026年1月2日 D1〜1月14日 D9（10:42回付、14:36承認）。1月13日 D8 のパック組立は途中の時刻で、1月28日の暫定表にだけ終点候補として残った。
- 従来の仕入先明細は1月12日 D7 15:49着・13日 D8 10:19照合、在庫証憑は13日 D8 11:28着・13:08照合。Angela が2月2日に元の時刻をイベント抜粋で渡した。
- 2月締め試行は3月2日 D1〜3月10日 D7（10:37回付、14:48承認）。目標は3月9日 D6。比較はD9→D7で2営業日短縮、目標との差は1営業日。

## Denton の二つの照合待ちと顧客側の点検

- 仕入先勘定（Accounts Payable）は3月6日 D5 15:42の明細着で当日の15:00枠を過ぎ、3月9日 D6 10:25に照合完了。D6の11:00回付には間に合う時刻だった。
- 在庫カットオフ（Stock Finance）は3月9日 D6 09:18着が署名なし、11:26着の差替えが利用可能で13:10に照合完了。D6の11:00回付を過ぎ、パックはD7へ繰り越し。
- 仕入先は対象月と口座が一致し月末残高のある仕入先明細、在庫は締め対象日・受領参照・署名のある GRNI（Goods Received Not Invoiced）抜粋を受領・検証して照合を再開する。
- 次回用の点検表に保留理由・担当・次回確認時刻を残し、回付日の11:00までにパック担当へ完了または保留を連絡する。試行で済んだ照合は完了、次回の実績欄は未記入。
- 3月16日11:30の結果会は Angela・Nicholas・Connor・Neha が出席。Angela が Denton 側での点検を引き取り、Accounts Payable と Stock Finance が各工程を担当する。
- HRA-DEN-CLOSE-BRF-2026-004 は3月11日 v0.2（Nicholas の説明案）、12日 v0.3（Elizabeth の赤字）、16日 v1.0（会議用 PPTX と回覧 PDF）。配布の点検手順は別文書 HRA-DEN-CLOSE-NTE-2026-001 v1.0、点検 XLSX は別添。

## Denton の日程・イベント記録と結果の送付

- 顧客窓口は Angela Wilkins <angela@denton-prepared-foods.example>。Nicholas は nicholas@holt-reeves.example、Connor は connor@holt-reeves.example。以下のメールは新規件名で、日時は GMT。
- 1月22日09:24 Angela→Nicholas「Calendar for the February close trial」（Denton 日程 PDF）。2月2日10:11 Angela→Nicholas、Cc Connor「The December approval time」（12月イベント CSV）。
- 3月10日15:22 Angela→Nicholas、Cc Connor「February trial event log」（2月試行イベント CSV）。3月16日15:05 Nicholas→Angela「February close results and the two desk checks」（結果 PDF、手順 PDF、点検 XLSX）。

## Holt の Denton 出張費照合と振替

- 2月10日 Teresa Green と Nicholas が仮配賦 GBP 1,340 を照合。別顧客の宿泊 GBP 220 を正しい請求先へ同日振り替え、Denton の社内請求根拠は GBP 1,120。振替理由と明細は Holt 内部の請求資料に限る。
- Teresa <teresa@holt-reeves.example> → Nicholas、2月10日10:37 GMT「Move the extra hotel night」。照合済みの社内経費 XLSX を添付。

## Marston の班長指名と4週間の初品試行

- 2024-10-09、Caroline が Trafford T2 の取りまとめ役を朝班 Gareth Pritchard（夕班 Julie Naylor）、Warrington W1 を朝班 Martin Devlin（夕班 Helen Rigby）に決めた。4人とも Marston の班長で、自班の初品承認と交代時の確認を受け持つ。
- 件名「Leads for T2 and W1」、10月9日09:14 BST Caroline → Nicholas（Cc Siobhan）。指名を知らせ10日の開始確認へつなぐ新規メール。添付なし。
- 10月10日10:00 BST、Caroline・Nicholas・Siobhan・Gareth・Martin が T2／W1 の B420・S3 で10月14日〜11月10日の4週を試行と決定。両取りまとめ役が週次原票を確かめ、Connor が重量を照合する。
- W1 は10月16日に Siobhan が朝夕の切替と班内の承認を各1回確認。T2 は17日に Siobhan・Oliver が朝夕を観察。W1 の16日の2例では、交代をまたぐ未処理箱は発生しなかった。

## Trafford の戻し時刻の欠測と保留札の採用

- Siobhan の朝班用 HRA-MAR-COST-EV-2024-002 v0.1 は10月11日14:10 BST。Julie が17日17:26 BSTに同番号の v0.2 を返し、班をまたぐ箱の札、受取側の記録と戻し時刻の記入先を追記した。
- T2-241017-B は10月17日16:42 BSTに切替、17:00の交代時に初品3枚・1.8 kgを保留。18日朝の照合でも次班が良品へ戻した署名・時刻は裏づけられず、戻し後の良品量も補記しない。
- 10月18日11:30 BST、Caroline・Nicholas・Siobhan・Gareth・Julie・Martin・Helen が、21日から札を箱に付けたまま受け渡す方式を採用。仕様照合と班長承認の後、受取側班長が実際の良品戻しに立ち会い署名と戻し時刻を記録する。札なし・不一致・未承認なら保留を続ける。
- 基準は MCP-OPS-STD-2024-014 Rev 3。切替・詰まり復旧とも3枚の照合と班長承認を続け、切替ロスと再始動ロスは別記する。追加する保留札は交代をまたぐ箱に使い、受取・承認・実戻しを同一の時刻として転記しない。
- 件名「Tagged boxes from today」、10月21日09:20 BST Siobhan → Caroline・Gareth・Julie・Martin・Helen。HRA-MAR-COST-BRF-2024-009 v1.0 の回覧PDFと保留札台帳 XLSX を実添付する新規メール。
- 班長のアドレスは `gareth.pritchard@marston-carton.example`、`julie.naylor@marston-carton.example`、`martin.devlin@marston-carton.example`、`helen.rigby@marston-carton.example`。

## Marston の試行票と交代時重量の照合

- T2-241022-B は10月22日 BST の夕班 Julie が HT-07 の箱に S3 初品3枚・1.8 kgを残す。Siobhan が16:54に箱、16:56に札を撮影。翌23日08:12 Gareth 承認、08:16署名・良品戻し。
- W1-241029-B の HW-04 は10月29日 GMT の夕班 Helen から朝班へ残した切替後の初品3枚・1.5 kg。翌30日08:18 Martin 承認、08:24署名・良品戻し。
- 夕班の対象ラン全体の交代時点を、投入／良品／切替ロス／再始動ロス／その他／保留の順に kg で記す。T2 10月17日＝480.0／457.2／15.0／0.0／6.0／1.8、T2 10月22日＝510.0／488.2／14.0／0.0／6.0／1.8、W1 10月29日＝500.0／476.5／12.0／5.0／5.0／1.5。良品は先行ラン分を含み、W1 の再始動5.0 kgは先行ランの別事象。
- 照合は夕班枠の交代時点と、後でその枠に箱の戻しだけを反映した時点を比較する。良品／保留は HT-07 が490.0／0.0 kg、HW-04 が478.0／0.0 kgになり、他の重量は据え置く。17日の戻し反映後の値は不明。翌朝の班の新規生産とは合算しない。
- 件名「HT-07 back in good stock」、10月23日10:39 BST Gareth → Siobhan・Julie（Cc Connor）。08:12承認と08:16署名・戻しを連絡する新規メール。添付なし。
- 11月11日11:00 GMT、Caroline・Nicholas・Siobhan・Connor・Gareth・Martin が4週の記録を締めた。17日の欠測は未立証のまま残し、札と重量の照合2例と交代演習を引取判断に使う。試行例から歩留まりへの効果は推計しない。

## Marston の交代演習と班長への引渡し

- 11月14日 T2、15日 W1 の交代演習では札 EX-04 で3枚を扱い、仕様照合が通る場面と別仕様で保留を続ける場面を練習。T2 は受取りで署名欄を先に埋めかけて再演し、W1 は別仕様を止めたが実戻し時刻欄を探した。
- Caroline 発行の両面早見表 MCP-OPS-QRC-2024-001 Rev 1 は11月21日発行、22日発効。表面は送出、裏面は受取側の承認・署名・実戻しを扱う。参照元の作業標準番号と版は MCP-OPS-STD-2024-014 Rev 3。
- 11月22日10:00 GMT、Caroline・Nicholas・Siobhan・Gareth・Julie・Martin・Helen。T2 と W1 の班長が札方式を引き取り、Gareth・Martin が22日中の旧指示紙回収を確認し、25日の週から未解除札点検を主導する。
- HRA-MAR-COST-BRF-2024-011 は11月20日の確認稿 v0.3 と11月22日の投影・回覧 v1.0。引取の確定は22日10:00の会議で記録する。
- 件名「First-off handover papers」、11月22日13:14 GMT Nicholas → Caroline・Gareth・Julie・Martin・Helen（Cc Siobhan・Connor）。BRF-2024-011 v1.0 回覧PDF、試行票・重量の照合 XLSX、早見表 Rev 1 PDF の3点を実添付する新規メール。

## Whitfield の3月候補週と月末当番の照合

- 2025年2月3日、Kenneth は通常の国内仕入先支払の07側について3月17日週・24日週を検討するよう依頼。対象部門、開始日、09側の変更は未承認。固定日先行の社内旧案 HRA-WHI-DIAG-BRF-2025-008 v0.1 は17日を仮の起点、24日を次点とした。
- 開始週は初めの連続3日（17・18・19日または24・25・26日）に各90分、15:00〜16:30 JST の07枠を確保し、通常支払を続けられる正担当・代行が両方とも勤務上空いていることを条件とする。通常の完全な束は14:45 JSTにAPから届く見込みで、07の通常当番は16:30で交代枠を終える。
- 2月10日の顧客抜粋では、通常側に正担当 JP07-P と代行 JP07-D が6日とも15:00〜16:30 JSTで載る。月末側は3月19日の勘定照合14:30〜16:30、26日の月末差異確認15:00〜16:45を JP07-P と Close Reviewer B が各々担当し、途中交代不可。
- 2月17日09:00 GMT、Kenneth・Nicholas・Siobhan が月末の途中交代不可と通常束の時刻を確認。2月24日に Kenneth が JP07-D と Close Reviewer B は同一人で、別の代行は指名されていないと確認。
- Connor の HRA-WHI-DIAG-PLN-2025-003 は2月19日 v0.1 から2月25日 v0.2 へ訂正。旧計算は JP07-P を外しても、JP07-D を Close Reviewer B と別人扱いし、19日と26日の枠を可とした（旧判定は正担当・代行のどちらかが残れば可）。訂正後の勤務上の人数は両週とも日順に2・2・0、両名を確保できる枠は各週2/3。これは権限や着手の確認とは別。
- 3月10日09:00 GMT、Kenneth・Nicholas・Siobhan・Connor が月末当番を動かさず、早枠13:30は通常束の到着より75分早く、遅枠16:30は07枠の終了に当たるため採らないと確認。支援の仮押さえは顧客側の当番に算入しない。
- 17日週の着手前4週の候補は2月17日〜3月16日、24日週は2月24日〜3月23日（両端を含む）。どちらも計画上の窓であり、記録確保や基準期間の合意は済んでいない。

## Whitfield の3月見送りと次の候補を出す条件

- 2025年3月26日09:00 GMT、Kenneth・Nicholas・Siobhan・Connor の判断会で Kenneth が今期の開始を見送り、通常支払を現行経路で続けると決めた。次の候補週は未定。28日に Siobhan・Neha の開始支援の仮押さえを閉じる。
- 次の候補を出す前に Kenneth が両当番表で最初の連続3日各90分の正副担当の空きと07の代行権限を確認する。Siobhan・Neha が受渡しと証跡、Connor が着手前4週の原記録を照合し、着手には Kenneth の承認が要る。09の変更判断は別で、12の Treasury 二重確認は維持。
- Kenneth に渡す2点は、3月26日付の候補週比較 HRA-WHI-DIAG-NTE-2025-004 v1.0（PDF）と、3月25日付の6枠集計 HRA-WHI-DIAG-PLN-2025-008 v1.0（独立した XLSX）。
- 2月3日09:18 GMT、Kenneth → Nicholas（Cc Siobhan）「March windows for Japan payments」、候補週の検討依頼、添付なし。2月10日09:14 GMT、同じ差出人・宛先・Cc で「Japan Finance duty slots」、勤務枠 CSV を実添付。
- 2月24日09:21 GMT、Kenneth → Nicholas・Siobhan（Cc Connor）「Identity of the close reviewer」、名寄せの回答を別件名の新規メールで送る。添付なし。
- 3月17日11:21 GMT、Nicholas → Kenneth（Cc Siobhan）「March approval slot map」。HRA-WHI-DIAG-BRF-2025-010 v1.0 の投影資料から書き出した PDF を実添付し、Japan Finance 側の照合を頼む。
- 3月26日11:34 GMT、Nicholas → Kenneth（Cc Siobhan・Connor）「March decision and next window」、比較 PDF と別添集計 XLSX を実添付。3月27日09:16 GMT、Kenneth → Nicholas（同Cc）が「Re: March decision and next window」で先信を引用し、現行継続と再照会を確認。返信に新規添付なし。

## Meadowbank の混在票と購買時刻の確認

- Colin Houghton が4月14日に購買要領 MBC-OPS-PUR-GD-2025-001 と記入見本 MBC-OPS-PUR-EX-2025-001（ともに Issue 1）を渡した。4月15日10:30の確認は Colin・Nicholas・Neha。
- 記入見本 MB-214 は既存 Site 02 の4月10日の例。ペーパータオル6箱の購買行は受付控えの09:12から承認台帳の11:46まで2時間34分（BST）。同票の別行は臨床側への回付区分だけを示す。
- 現行の購買経路は施設で受付、施設事務で行を区分、購買承認者が決裁、その後発注へ引渡し。臨床側への回付は施設内で別経路に進み、購買時間の測定は受付から購買承認まで。
- 施設側から渡すのは Site code、Purchasing line ref、Received at、Purchase approved at の4列。施設コードと購買行参照を照合キーにし、原時刻は受付控え・承認台帳に戻って Colin が確認する。票全文・自由記述・臨床情報は渡さない。
- 承認日時の空欄は承認待ちとして扱い、承認済みなのに原時刻が欠ける場合、日付のみ、時刻逆転は要照会。いずれも仮の時刻を補わず、両端を確認できるまで時間を計算しない。

## Meadowbank の範囲審査と固定報酬の合意

- 4月28日11:30に Nicholas・Elizabeth・Joanne が審査。Elizabeth は全施設展開を差し戻して3施設の証拠収集を先行させ、Joanne は混在票全文の受領案を戻した。
- 選択肢 HRA-MEA-BUY-BRF-2025-003 は4月25日 Nicholas の v0.1、28日 Elizabeth の v0.2 赤字、5月1日 Nicholas の v0.3。データ条件 HRA-MEA-BUY-REV-2025-001 は4月29日 Nicholas の v0.1、30日 Joanne の v0.2 赤字。
- 5月12日10:30に Colin・Nicholas・Neha が3施設・10週を見積りの前提にした。既存の施設コードは Site 01、Site 02、Site 03。各施設4枠の面談を予定し、契約時点で実施実績はない。
- 人日配分 HRA-MEA-BUY-PLN-2025-001 は Connor の5月9日 v0.3 と5月16日 v1.0。訪問は各施設5人日で15人日、机上は明細検証12、比較と照会18、報告・引継ぎ15で45人日、総計60人日。
- Colin 向けの見積説明 HRA-MEA-BUY-BRF-2025-006 v1.0 は5月16日の PPTX と同内容の回覧 PDF。GBP 68,000 の内訳は訪問・経路確認18,000、検証・分析42,000、報告・引継ぎ8,000。配分 XLSX は別添。
- 5月19日に Colin（Meadowbank 事務長）と Elizabeth（Holt パートナー）が MBC-OPS-PUR-AGR-2025-001 Issue 1 に署名。既存3施設・5月20日〜7月28日の10週・固定報酬 GBP 68,000。臨床業務と全施設展開を除き、範囲変更は両社の書面承認。
- 納入物は現行経路図、承認時間の分析と推奨策、月次点検の引継ぎ。Meadowbank が4列を抽出し、Colin が照会を担当。Holt は指定案件チームにアクセスを限定し、Meadowbank の最終成果物受領後30暦日以内に作業用抜粋を削除する。

## Meadowbank の購買資料・契約の送付

- 全通 BST（+01:00）。Colin は colin@meadowbank-care.example、Nicholas は nicholas@holt-reeves.example、Elizabeth と Joanne は elizabeth@holt-reeves.example と joanne@holt-reeves.example。
- 4月14日13:08 Colin→Nicholas「Purchasing request papers」。購買要領 PDF と記入見本 PDF を添付。
- 5月2日11:19 Nicholas→Colin「Timing fields for the review」（項目辞書 XLSX 添付）→5月6日09:21 Colin→Nicholas「Re: Timing fields for the review」（元メールを引用、今回の添付なし）。
- 5月16日11:12 Nicholas→Colin「Papers for Monday’s agreement」。見積説明 PDF と人日配分 XLSX を添付。
- 5月19日12:18 Colin→Nicholas、Cc Elizabeth・Joanne「Purchasing review agreement」。署名済み契約スキャン PDF を添付。

## Meadowbank の購買面談と交代時の回付確認

- 5月20日10:00に Colin・Nicholas・Neha・Oliver・Connor が開始を確認。Oliver は Site 01〜03 に各4面談を割り当て、Colin が各施設の窓口と調整した。
- 5月29日の Site 02 施設事務面談で、Neha と担当者が受付控え・行区分・承認台帳・発注を書き、遅い受付を置くトレーと引継ぎを疑問として欄外に残した。Nicholas は11:18に紙を撮影。
- 6月25日14:00の Colin・Nicholas・Neha・Oliver の確認で、7月1日から既存3施設で各班の交代時に未回付の購買行を1回読み合わせると決めた。受付控えと承認台帳の記録方法は維持した。
- 7月21日10:00の週次確認に Colin・Nicholas・Oliver・Neha が出席。予定12枠中9枠実施、未実施は7月8日の Site 01 遅番受付、10日の Site 02 夕方承認当番、17日の Site 03 の金曜引継ぎ担当への聞き取り。
- Colin と Nicholas は通常担当の3班を含めてから最終提言を出すと決め、7月28日を進捗のみ、8月4日10:00を結果会とした。再訪は Oliver が7月23日15:30（Site 01）、24日16:00（Site 02）、25日15:00（Site 03）に行い、計12枠を完了。
- 再訪では、Site 01 は遅番も受付時刻を控えに記す、Site 02 は承認決裁と後の入力を分ける、Site 03 は金曜から持ち越しても受付時刻を維持すると確認。原時刻の採否は各班の説明と別に原記録で確認する。

## Meadowbank の受付から購買承認までの期間比較

- 基準群は5月20日〜6月13日受付（6月20日14:05 BST の抜粋）、試行群は7月1〜18日受付（7月25日16:50 BST の抜粋）。Colin が施設側で受付窓への所属を確認して各13購買行を抽出。受領 CSV は契約どおりの4列とし、時分付きの原時刻は +01:00 を保持する。
- 両端の原時刻が確認済みで順序が正しい行を算入し、受付から購買承認までの24時間を1暦日とする。土日・交代時の滞留も含め、発注への引渡しと転記は計測端点に使わない。
- 各群の算入件数は Site 01／02／03 の順に3／3／5、合計11。施設別中央値は基準群4.0／5.0／8.0日、試行群2.5／3.2／4.5日。旧表 v0.2 は3施設の中央値を単純平均し、表示値を5.7／3.4日とした。
- 基準群の除外は Site 02 / B-091（受付日付のみ）と Site 03 / B-097（承認が受付より前で原時刻を確定できず）。試行群は Site 01 / P-116（基準時点で承認待ち、承認欄空欄）と Site 03 / P-118（承認済みだが受付控え未確認、受付欄空欄）。欠落を推定で埋めない。
- Site 02 / P-109 は7月7日09:00受付、10日13:48承認で76時間48分。7月10日18:03は台帳入力。7月29日に Colin が両原時刻と4除外の状態を回答し、スナップショットの確定時刻を差し替える行はなかった。
- 7月28日10:00の進捗確認は Colin・Nicholas・Oliver。面談完了と7月抜粋の受領を確認し、5行照会の回答を翌日15:00までとした。承認日数はこの会議では提示しなかった。
- Connor は7月30日に旧 v0.2 を取り下げ、HRA-MEA-BUY-TIM-2025-001 v1.0 に2群26行と採否を保存。各群の算入11行を3施設一緒に並べたときの第6位は120時間／76時間48分、表示中央値は5.0日／3.2日。Deepa が同日に独立検算した。
- 結果会資料 HRA-MEA-BUY-BRF-2025-010 は7月31日 Nicholas の v0.3、同日 Elizabeth が更新した v0.4、8月4日 Nicholas の v1.0。1.8日は観測差とし、交代時の読み合わせ単独の効果とは断定しない。

## Meadowbank の購買結果と月次点検の受領

- 8月4日10:00の結果会は Colin・Nicholas・Neha・Oliver・Connor。3施設で読み合わせを継続し、8月受付分を施設事務が9月4日12:00 BST時点の4列と未確定の行参照にまとめ、Colin が9月5日に初回点検する。承認待ちと欠測・逆転は理由別に確認し、中央値は全施設の算入行から出す。
- 引渡しは Holt の提言 HRA-MEA-BUY-NTE-2025-002 v1.0、Colin の施設事務用記入例 MBC-OPS-PUR-EX-2025-002 Issue 1、月次点検 HRA-MEA-BUY-TIM-2025-002 v1.0 の3点。記入例と点検表には P-109 の算入例と P-116 の承認待ち例を使う。
- Colin は8月4日14:18に最終納入物の受領を確認。契約の30暦日を適用し、Holt の作業用抜粋は9月3日までに削除する。8月4日の手控えは期限の記録で、削除実績は記さない。

## Meadowbank の再訪・原時刻照会・点検資料のメール

- 全通 BST（+01:00）。Holt は nicholas、oliver、neha、connor @holt-reeves.example、Colin は colin@meadowbank-care.example。
- 6月20日14:23 Colin→Nicholas、Cc Connor「Baseline receipt and approval lines」（基準群 CSV 添付）。
- 7月21日08:48 Oliver→Nicholas、Cc Neha「Three interview slots still open」（添付なし）。
- 7月21日11:27 Nicholas→Colin、Cc Oliver・Neha「Review date and the three return visits」→7月22日09:06 Colin→Nicholas、Cc Oliver・Neha「Re: Review date and the three return visits」（先信を引用、両通添付なし）。
- 7月25日17:04 Colin→Nicholas、Cc Connor「Trial receipt and approval lines」（試行群 CSV 添付）。
- 7月28日11:18 Connor→Colin、Cc Nicholas「Questions on five purchasing lines」（照会 DOCX 添付、回答期限7月29日15:00）→7月29日14:46 Colin→Connor、Cc Nicholas「Re: Questions on five purchasing lines」（先信を引用、今回の添付なし）。
- 8月4日11:34 Nicholas→Colin、Cc Neha・Connor「Purchasing findings and monthly check」（提言 PDF・記入例 PDF・点検 XLSX 添付）→同日14:18 Colin→Nicholas、Cc Neha・Connor「Re: Purchasing findings and monthly check」（先信を引用、今回の添付なし）。
- 2025年8月4日11:34 BST 元便の Message-ID は `<3a432ccfb35646c292969a8b597d4e9c@holt-reeves.example>`。添付の保存名は `01 Aug - Purchasing recommendations.pdf`、`01 Aug - Monthly timing example.pdf`、`01 Aug - Monthly timing check v1.0.xlsx` の順。

## Meadowbank の8月受付分と初回点検

- 2025年、時刻は BST（+01:00）。8月6日11:15に Colin と Nicholas が初回点検の日程と照会窓口を再確認。Colin が8月21日に施設保管票の記入説明 MBC-OPS-PUR-GD-2025-002 Issue 1 を出し、差戻し日・後続行参照・決裁参照を控えと台帳に残す。
- 9月2日に Colin が今回の置換参照つき購買4列の閲覧用控え・集計・演習例の共有に同意し、Elizabeth が確認、Joanne が記録。原控え・台帳・参照の対応鍵は施設内。旧調査の作業領域・作業用コピーの片付けは Connor と Nicholas が9月3日に確認し、旧調査の期限と新しい点検控えの取扱いを分ける。
- 8月受付分のスナップショットは9月4日12:00、Colin が同日13:07に4列を出力。Site 01〜03で各10行、計30行。未確定は Site 01 A-209（8月29日11:20受付、承認空欄）、Site 02 A-229（8月27日の日付のみ、8月29日10:00承認）、Site 03 A-249（受付欄空欄、8月28日15:30承認、施設側で8月受付分と確認）。
- 9月5日10:00に Colin・Nicholas・Connor が初回点検。Colin が A-201/A-202 の同じ決裁時刻を見つけ、暫定集計を配布前に止める。正しく異なる行参照の組でも同じ依頼が2行あり、元行にも後続行と同じ決裁日時が表示される場合があった。
- 9月9日14:30に Colin・Neha・Connor が施設で調べる証拠の所在を電話で確認。9月10日12:00までに Colin が3施設の控えと台帳を照合し、受付控えの続きと品目範囲、決裁の独立性を回答する。

## Meadowbank の再提出4組と別決裁2組

- 以下は施設外向け置換参照。元行／後続行の順に記す。同件は元控えが後続を指し、品目範囲も決裁も一つ。30行の閲覧出力では各行に同じ決裁時刻が表示されるが、訂正時は元受付から単一の決裁までを元行で1件として計時し、後続参照は追跡用に保持する。
- Site 01 A-201/A-202：清掃用クロス12箱、納入先欄の補記。8月6日09:00／7日11:00受付、8日10:00決裁 D-301。A-201 を計上（49時間）、A-202 は後続（暫定23時間）。
- Site 01 A-203/A-204：使い捨てエプロン6箱、費用欄の補記。8月12日10:00／13日09:30受付、14日14:00決裁 D-304。A-203 を計上。
- Site 02 A-221/A-222：ラベルロール8巻、包装単位の記載を補記。8月18日09:15／19日13:00受付、20日15:15決裁 D-311。A-221 を計上。
- Site 02 A-223/A-224：8月20日09:00受付・21日10:00決裁 D-312 のペーパータオル6箱に対し、清掃用ワイパー2箱が21日13:00受付・22日12:00決裁 D-313。元品の決裁後に増えた別品目で、A-223・A-224 の両方を計上（25時間・23時間）。
- Site 03 A-243/A-244：ごみ袋4箱、納品曜日の補記。8月26日10:00／27日10:30受付、28日09:00決裁 D-321。A-243 を計上。
- Site 03 A-245/A-246：8月27日09:30受付・28日09:00決裁 D-322 の洗剤4箱に対し、詰替えノズル6個が28日11:00受付・29日11:30決裁 D-323。ノズルの別決裁を購買台帳と発注控えで確認し、A-245・A-246 の両方を計上。
- HRA-MEA-BUY-TIM-2025-003 は Connor の9月5日 v0.1 と9月11日 v1.0。両版に元30行を保持。26件＝算入23＋承認待ち1＋時刻未確認2。施設順の件数8／9／9、算入7／8／8。暫定算入27、6組すべてを寄せる仮案なら24件・算入21。確定中央値は全施設の算入23件の未丸め経過日数から求める。

## Meadowbank の施設当番との読合せと次回点検

- 9月12日10:00の採否確認は Colin・Nicholas・Connor・Neha。8月の採否と分母を確定し、未確定3件の照会は Colin に残す。Nicholas の配布用対照紙 HRA-MEA-BUY-NTE-2025-003 v1.0 の例は A-201/A-202 と A-223/A-224。
- 読合せ資料 HRA-MEA-BUY-BRF-2025-012 は9月17日 Neha の v0.1、18日 Nicholas の赤字 v0.2、19日 Neha の v1.0。実習は A-201/A-202 と A-245/A-246、短問は A-229。答え合わせまで結論を伏せる。
- 9月24日11:00から25分、Colin、Site 01〜03 各当番1人、Nicholas・Neha・Oliver が読合せ。日付だけを午前0時とせず A-229 は時刻照会へ。9月分は10月3日12:00で締め、10月6日10:00に Colin が施設側で照合と集計を担当。施設原本は施設の担当者が持ち、Holt の Nicholas は手順照会の窓口。
- 次回用は Connor の HRA-MEA-BUY-TIM-2025-004 v1.0。9月16日の引渡し版は未入力で算入0、中央値空欄。9月30日は窓口・担当の確認で、10月の実施結果はまだない。

## Meadowbank の8月点検資料のメール

- 全通 BST。9月4日13:19 Colin→Nicholas、Cc Connor「August purchasing lines」（購買明細 CSV 添付）。
- 9月8日15:02 Nicholas→Colin、Cc Connor・Neha「Checks on six August pairs」（照会 DOCX 添付）→9月10日11:03 Colin→Nicholas、Cc Connor・Neha「Re: Checks on six August pairs」（引用、照合 XLSX を新規添付）。
- 9月22日14:12 Nicholas→Colin、Cc Neha・Oliver「Papers for Wednesday read-through」（読合せ PPTX、訂正対照 PDF、次回点検 XLSX の順に添付）。
- 9月26日10:27 Colin→Nicholas、Cc Neha・Oliver「October purchasing check ownership」（読合せ後の新規便、添付なし）。

## Pioneer の2拠点での需要共有の試行

- 2025-08-13 14:00 BST に Meera・Nicholas・Neha・Connor が Site 1 と Site 2 で8月18日〜9月10日の試行を確認。各拠点の入力担当から Buying 窓口の Meera に初報を送り、変更は依頼参照ごとに数える。この試行で使用したのは手元の共有表。
- 締切は必要日の前営業日15:00 EDT（BSTでは20:00）。15:00ちょうどまでを通常枠とする。Pioneer の両拠点は土日と2025-09-01が休業で、9月2日必要分の締切は8月29日15:00 EDT。
- 拠点窓口は `site1.intake@pioneer-trade.example` と `site2.intake@pioneer-trade.example`。Meera・Nicholas・Neha・Connor・Paul・Oliver のアドレスは「Pioneer の現行例外要領と緊急申請の照会」の記録を使う。
- 独立した開始の連絡「Contacts for the two site trial」は8月11日14:07 BST、Meera → Nicholas・Neha、添付なし。「Monday trial desk note」は8月15日14:16 BST、Meera → 両拠点の受付窓口（Cc Nicholas、Neha）、`14 Aug - Pilot desk instructions.pdf` を実添付。
- `demand_changes_sep.csv` は9月10日に書き出した8件。初報の受領は8件とも締切前。上書きで表の初報数が抜けたのは DSR-214・226・233。9月15日に2件を別の控えで突合できたが、原 CSV では3件とも初報数を空欄のまま保持する。
- 各行の時刻は EDT、単位は cases。以下の必要日の前営業日が各行の初報受領と変更記録の日。記載の変更時刻は、試行の共有表で変更が記録された時刻。
- DSR-214（Site 1、shipping labels、必要日8月20日）：8月19日14:12受領、15:17に156。Buying の受領控えで初報120を確認し、締切後増分36。
- DSR-219（Site 2、carton dividers、必要日8月22日）：8月21日14:03受領で84、14:41に72。締切前の減12。Site 2 が変更前後の控えを保存。
- DSR-226（Site 2、sealing tape、必要日8月27日）：8月26日13:31受領、15:24に90。Site 2 の送付控えと Buying の受領記録で初報60を確認し、締切後増分30。
- DSR-233（Site 1、pallet wrap、必要日8月29日）：8月28日14:09受領の見出しのみ、15:33に110。初報数と増分は10月3日時点でも空欄で Meera が照会を継続。
- DSR-241（Site 1、packing sleeves、必要日9月4日）：9月3日13:52受領で45、14:56に65。締切前の増20。
- DSR-247（Site 2、corner boards、必要日9月5日）：9月4日14:35受領で100、15:06に124。締切後増分24。
- DSR-252（Site 1、pallet covers、必要日9月9日）：9月8日14:28受領で96、15:12に80。締切後の減16は通常の数量調整として Buying に知らせる。
- DSR-259（Site 2、carton inserts、必要日9月10日）：9月9日14:20受領で68、15:00に80。締切内の増12。
- 「The demand changes extract」は9月10日16:24 BST、Meera → Connor（Cc Nicholas、Neha）、`demand_changes_sep.csv` を実添付した独立した送付。
- 1通目「Three missing first quantities」9月11日14:04 BST、Connor → Meera（Cc Nicholas、Neha）。2通目「Re: Three missing first quantities」9月15日14:27 BST、Meera → Connor（Cc Nicholas、Neha）が1通目を引用して回答。両通とも添付なし。

## Pioneer の初報の保管と変更分の引渡し

- Neha の引渡し案は HRA-PIO-BUY-EV-2025-006。8月29日 v0.2 は未確認分の照会担当が曖昧。9月16日に Elizabeth が DSR-233 の110を増分と読める点を指摘し、9月17日 v0.4 で Meera が原数量を拠点へ確認する手順を明記。
- Connor の9月16日の8件の対照表は HRA-PIO-BUY-DCH-2025-001 v1.0。締切後の正の差を確認できたのは DSR-214・226・247 の3件。表の回付列は改訂後の判断例で、実際の例外申請や承認を遡って認定しない。
- 元の受領控えを保存し、原参照を使って変更時刻と更新数量を別行に記す。締切後の確認済み増分だけを PTD-BUY-EXC-2025-001 Rev 2 の数量欄に回し、必要日・理由・依頼元・証拠を添える。既存の Buying の決定と時刻を記録してから発注する。
- 9月18日の画面注記は別行を使う演習用 Excel。DSR-214 の14:12の120と15:17の156を並べ、+36を例外申請に写す箇所を示す。画面には判断・送信機能を持たせない。
- 役割演習 HRA-PIO-BUY-BRF-2025-011 は9月19日 v0.2 と9月23日 v1.0。9月24日14:00 BST（09:00 EDT）、Meera・Neha・Nicholas と各拠点の受付担当が、DSR-214 の例外増分36と DSR-233 の照会を入力役・Buying 役で確認。
- 「Role exercise for both sites」は9月23日16:04 BST、Nicholas → Meera・両拠点の受付窓口（Cc Neha）、`23 Sep - Site role exercise v1.0.pptx` を実添付した独立した送付。
- 「Intake examples for the site desks」は9月29日14:18 BST、Meera → 両拠点の受付窓口（Cc Nicholas、Neha）、`26 Sep - Site intake examples.pdf` と `18 Sep - Demand entry fields.png` を実添付した独立した送付。受付例は HRA-PIO-BUY-NTE-2025-003 v1.0。
- 「Pilot evidence and record ownership」は10月3日13:08 BST、Nicholas → Meera（Cc Neha、Connor）、`02 Oct - Pilot record and custody.pdf` と別添 `16 Sep - Demand revision comparison.xlsx` を実添付した独立した送付。
- 10月3日14:00 BST に Meera・Nicholas・Neha・Connor が引渡しを確認。対象は2拠点のまま。入力元が原控えと変更行を残し、Meera が Buying の例外判断と時刻を保管して DSR-233 の照会を引き取る。Holt は確定対照表を共有控えとする。

## Whitfield 追加3部門の担当申告と受領の照合

- 2025-10-13 までに07の正副を3部門とも申告。席符号は Tooling が T07-P／T07-D、Maintenance が M07-P／M07-D、Facilities が F07-P／F07-D。P は正担当、D は代行。
- Japan Finance の07権限台帳を10月15日に照会。Tooling・Facilities は正副とも承認処理可、Maintenance は正担当だけ処理可で M07-D は閲覧のみ。Siobhan が15日の書面 HRA-WHI-DIAG-NTE-2025-006 v1.0 で回答し、17日に同じ範囲を再確認。
- Facilities の F-R41 は10月14日16:10 JST の送付控え。08の F-R14（同日16:18 JST）は別の束で、日付だけの照合を撤回。F-R41 の受取側の担当と時刻は10月17日時点で不明。
- Maintenance の M-R08 は10月15日16:52 JST に07の正担当から08が受領し、16:56 JST に両資料を開いたことを08担当が確認。正担当からの実受領は M07-D の権限の確認に流用しない。
- 10月16日08:30 BST、Neha・Siobhan と3部門の07担当席および Japan Finance の08当番が代行への机上引渡しを確認。Tooling の T-R26 は 17:42 JST に T07-D から08が受領、17:46 JST に08当番が同じ束の07判断と例外解消控えを開いた。
- T-R26 は机上引渡しの記録。Japan Finance が Holt に持出しを認めたのは席符号・束参照・欄名・時刻の抜き書き。Neha の HRA-WHI-DIAG-NTE-2025-007 v1.0 がこの受領例、原記録は Japan Finance の VDI。
- 「Records for the three desks」10月10日09:18 BST、Kenneth → Nicholas・Siobhan。3部門の確認依頼、添付なし。
- 「Approval rights for 07 cover」10月15日10:34 BST、Siobhan → Kenneth（Cc Nicholas）。権限確認の回答 PDF（NTE-2025-006）を実添付。
- 「Receipt example for Friday」10月16日11:46 BST、Neha → Kenneth・Siobhan（Cc Nicholas・Connor）。許可済み受領例 PDF（NTE-2025-007）を実添付。

## Whitfield の部門別開始判断と Tooling の入口確認

- 2025-10-17 09:00〜09:35 BST、Kenneth・Nicholas・Siobhan・Neha・Connor と Japan Finance の担当が確認。Siobhan が正副の権限・08の受領を照合し、Kenneth は両方を満たす Tooling のみ20日から適用、Maintenance は代行権限、Facilities は08の引取確認が未達で従来経路を継続と確認。
- HRA-WHI-DIAG-BRF-2025-012 は10月13日 Nicholas の v0.1、14日 Siobhan の赤字 v0.2、17日 Nicholas の v1.0。配布PDFは v1.0 の4枚の表示面。申告対受領 XLSX は別添。
- 「Monday routing for the three desks」10月17日11:52 BST、Nicholas → Kenneth（Cc Siobhan・Neha・Connor）。部門別開始判断の配布 PDF と申告対受領 XLSX を実添付し、Maintenance の権限は Kenneth、Facilities の受領は Neha が照会と伝える。
- Tooling は20日以降 JST の初回適格06から WCL-JP-FIN-PAY-2025-002 v1.0 の該当経路を適用。進行中は元の経路で完了し、12の Treasury 二重確認は存続する。
- 入口確認の2例は JST。T-P48 は10月17日15:50 が初回適格06、20日10:10 は再回付で旧経路。T-P52 は10月20日09:12 が初回適格06で新経路。両方とも経路の確認例。

## Whitfield Maintenance の権限と Facilities の受領の再照会

- Maintenance は Kenneth が Japan Finance の権限台帳担当に照会。必要なのは M07-D または代替席の07承認処理権限と有効日・確認者。Facilities は Neha が Japan Finance の08受領当番に照会し、F-R41 の受領者と07判断・該当する例外証跡を開いた時刻を求める。
- Japan Finance の業務宛先は権限台帳担当 `finance.authority@whitfield-components.example`、08受領当番 `finance.receiving@whitfield-components.example`。
- 「Maintenance deputy authority」1. 10月22日09:34 BST、Siobhan → Kenneth・Japan Finance 権限台帳担当（Cc Nicholas）、再照会PDF HRA-WHI-DIAG-NTE-2025-009 v1.0 を実添付、27日回答希望。2. 10月27日09:12 GMT、Kenneth → Siobhan・同台帳担当（Cc Nicholas）、「Re: Maintenance deputy authority」で1の確認項目を引用し閲覧のみ・有効日と別の代行未定と回答。新規添付なし。
- 「Facilities receiving record」1. 10月24日09:16 BST、Neha → Japan Finance 08受領当番（Cc Kenneth・Siobhan）、F-R41 を29日までに照会、添付なし。2. 10月29日09:23 GMT、08受領当番 → Neha（同Cc）、「Re: Facilities receiving record」で1を引用し受領・開封記録が見つからず F-R14 は別件と回答。新規添付なし。
- HRA-WHI-DIAG-BRF-2025-014 は11月5日 Nicholas の v0.1、7日 v1.0。7日09:00〜09:25 GMT、Kenneth・Nicholas・Siobhan・Neha・Connor が再確認。両部門は未達のまま従来経路を継続し、Siobhan は根拠がそろった部門だけを Kenneth に再提示。次の適用日は未定。

## Denton の締め診断の提案と契約

- 2025年11月3日に Angela が月次締めは通常9営業日と申告し、目標を6営業日とした。診断中の9日は依頼時点の申告値で、後の比較に用いる営業日の境界と時刻は未確定。
- HRA-DEN-CLOSE-EST-2025-001 v0.2（11月6日、Connor）は税別。証拠確認 GBP 14,000、読合せと工程診断 GBP 23,000、演習・引継ぎ GBP 12,000 で診断 GBP 49,000。立会い GBP 14,000 と定着確認 GBP 9,000 を加える支援案は GBP 72,000。
- 審査稿 HRA-DEN-CLOSE-BRF-2025-001 は11月7日の Nicholas v0.2 と11月10日の Elizabeth 赤字 v0.3。Elizabeth は6日を目標と示し、契約する診断と未承認の支援 GBP 23,000 を切り分け、試行の着手判断を Angela に戻すよう指摘。
- DPF-FIN-AGR-2025-001 v1.0 は11月14日発効。同日、Denton Prepared Foods Ltd の Angela Wilkins（Finance Director）と Holt & Reeves Advisory Ltd の Elizabeth Hargreaves（Partner）が署名。固定報酬は GBP 49,000 税別。
- 診断期間は11月17日〜1月16日、12月22日週を休止として8稼働週。対象は仕入先勘定・在庫カットオフ・パック回付、納入物は工程図・机上演習・試行前の確認事項。試行は Denton が運営し、追加支援は別途書面承認。

## Denton の締め担当の読合せと日程の机上演習

- 11月24日10:00 GMT、Angela・Nicholas・Neha と Accounts Payable、Stock Finance、パック担当が現行順序を読合せ。顧客からローカルに渡したのは6つの記録参照とその条件で、原帳簿や時刻履歴は渡していない。
- 買掛の口座一覧と在庫の受領参照は並行して準備できる。買掛照合には対象月・口座・月末残高のそろった仕入先明細、在庫照合には締め対象日・受領参照・署名のそろった GRNI（Goods Received Not Invoiced）抜粋が要る。
- 12月10日11:30 GMT の読合せで、パック担当は表紙などを先に組み、保留時は理由と再確認担当を見える位置に置くと確認。照合完了控え2件を受けてから回付し、Angela の承認は回付と別の段階に残す。
- 12月17日10:00 GMT の演習は Angela・Nicholas・Neha・Connor と3担当。HRA-DEN-CLOSE-BRF-2025-004 は12月12日 Neha の v0.2、12月17日の v1.0 でパックの組立・回付・承認を分割。
- 演習の仮のD6では、買掛完了10:00、在庫完了10:30または11:20、回付枠11:00。11:20のケースだけ回付を次の枠に送る。時刻・枠は教材の前提で、顧客の正式日程や観測値ではない。

## Denton の診断納入と試行担当の引継ぎ

- 2026年1月16日10:00 GMT、Angela・Nicholas・Neha・Connor と買掛・在庫・パック担当の引継ぎ会。Angela が買掛と在庫の2工程を指名し、Denton 側の着手判断と正副の指名を引き取った。パック回付・承認経路は維持し、日程と日数の境界は別途決める。
- 試行前に Angela が、両工程の正副担当、確認資料へのアクセス、在庫の署名権限、保留の連絡先を確認する。保留と完了は各照合担当からパック担当へ伝える。Holt の診断終了は1月16日。

## Denton の診断契約と納入のメール

- 以下は順にすべて新規件名、時刻は GMT。Angela・Nicholas・Connor のアドレスは既出の Denton 窓口と Holt のもの。Cc は elizabeth@holt-reeves.example、joanne@holt-reeves.example、neha@holt-reeves.example を使用。
- 11月3日09:17 Angela → Nicholas「Month-end close review」、添付なし。11月12日11:22 Nicholas → Angela（Cc Elizabeth、Joanne）「Diagnostic offer for Denton」、診断提案 PDF を実添付。
- 11月14日14:19 Angela → Nicholas（Cc Elizabeth、Joanne）「Signed close agreement」、署名済みスキャン PDF を実添付。
- 1月16日14:16 Nicholas → Angela（Cc Neha、Connor）「Close diagnostic handover」、試行前確認 PDF と工程図 PNG を実添付。

## Pioneer の S011 商業貸方の照合と請求候補からの取下げ

- S011/T4 は bin liners、USD 19.50/case（PTD-BUY-TRM-2025-001 Rev. 1）。BN-S011-104 の10月27日記録にある USD 1.10/case 相当はモデル照会の前提で、10月30日の書面単価と別。追加条件の承認参照・対象期間・承認済み貸方額は未確認。
- 2026-01-28 の回答で Meera が提示できた書面は T4 の単価のみ。同日15:15〜15:35 GMT、Meera・Nicholas・Deepa は Finance の一覧と受領欄を別々に確認することにした。
- 2月2日の Finance 抜粋は S011 の追加商業貸方が対象。未決一覧は同日時点で該当参照なし、通知受領欄は2025-10-01〜2026-02-02で該当参照なし。計上参照は確認できず、検索外の不存在や金額ゼロを意味しない。
- HRA-PIO-BUY-BRF-2026-007 は1月26日 Nicholas v0.1（USD 5,500 を条件付きの社内請求候補に仮置き、未送付）、2月5日 Elizabeth 赤字 v0.2、2月6日 Nicholas v1.0（候補から除外する提案）。
- 2月6日14:00〜14:35 GMT、Meera・Nicholas・Deepa。S011 の追加分を仕入先への請求候補から外し、Finance へ未収計上依頼を出さない。USD 5,500 はモデル残差、1月12日締めの5.6%は固定。新証拠の評価は承認・対象期間・通知・計上を照合した別の日付で行う。
- 条件・証憑対応表は Deepa の「S011 terms and evidence」。Finance の検索範囲の説明は HRA-PIO-BUY-NTE-2026-002 v1.0、取下げの保管用記録は HRA-PIO-BUY-NTE-2026-003 v1.0。

## Pioneer の次回仕入先交渉に使う書面条件と記録用紙

- 2026-02-20 14:00〜14:40 GMT、Meera・Nicholas・Neha・Deepa。Meera は、品目・単位、単価とは別の貸方の計算根拠と通貨、開始日・終了日と適用事象、双方の承認参照、通知発行期限・受領窓口を今後の交渉で書面確認すると決めた。今回の取引条件や遡及適用の合意はない。
- Buying は書面と通知の受領参照を渡し、Finance は通知・転記を区別して照合する。2月25日の読合せは Meera・Neha・Nicholas。承認済みで通知なし、通知ありで適用期間未確認の2ケースを使い、終了日・通知受領・転記参照を別欄にすることを確認。
- HRA-PIO-BUY-EV-2026-003 は Neha の用紙、2月17日 v0.2 から2月27日 v1.0 へ改訂。Meera 発行の PTD-BUY-EXC-2026-001 Rev. 1 は3月6日発効の条件確認要領で、既存の緊急申請要領とは別文書。同日に要領 PDF と記録用紙 DOCX を Buying の控えとして渡す。

## Pioneer の S011 照会と書面条件の送付メール

- 2026-01-27 14:08 GMT「S011 approval and credit trail」、Deepa → Meera（Cc Nicholas）、添付なし。01-28 14:16 GMT「Re: S011 approval and credit trail」、Meera → Deepa（Cc Nicholas）、元の質問を引用、添付なし。
- 02-02 14:24 GMT「S011 records for the evidence check」、Meera → Deepa（Cc Nicholas）。Buying メモ抜粋と Finance 検索抜粋の CSV 2点を実添付する独立送付。
- 02-04 13:34 GMT「S011 evidence comparison」、Deepa → Meera（Cc Nicholas）。条件・証憑対応表 XLSX と Finance 検索範囲 PDF を実添付する独立送付。
- 03-06 14:12 GMT「Written terms pack for Buying」、Meera → Nicholas（Cc Neha、Deepa）。条件確認要領 PDF と交渉記録用紙 DOCX を実添付する独立送付。

## Denton の3月締め当番と代理署名の演習

- 3月締めの時刻は Europe/London。3月27日まで GMT（+00:00）、3月30日以降の記録は BST（+01:00）。今回の照合対象は Stock Finance の4受領群のみ。11:00はパックへの回付枠で、パック全体の実際の回付・承認・所要日数はこの点検で確認しない。
- Denton の Angela Wilkins が代理指定を発行し、通常署名者の Hannah Mercer（Stock Finance）が証憑の検証、照合完了、保留と解除の通知を担当。Lewis Bennett は Stock Finance の代理署名者、Martin Shaw は締めパック担当。書面指定の対象期間と担当者が実際に署名する日を区別する。
- 当番要領 DPF-FIN-DUT-2026-001 v1.0 は Angela が3月26日に発行。席を外す前に担当と対象日を指定し、照合に使う票の対象日・受領参照・署名を確認する。旧票は失効表示して控えに回し、照合完了と参照が届くまでパックの在庫欄は保留。保留時は理由・担当・次回確認時刻を伝える。
- 3月30日10:00の演習は Neha Patel が進行し、Angela・Hannah・Lewis・Martin が参加。Nicholas は観察役として同席。3月31日の対象日を仮のカードに使い、当番表だけの引渡しは Martin が止め、書面の有効範囲を Angela が確認する手順を読み合わせた。
- 演習稿 HRA-DEN-CLOSE-BRF-2026-007 は3月25日の Neha v0.1 と Nicholas 赤字 v0.2、3月27日の Neha v1.0。同じ版系列に属し、4月9日の実件の判断稿 HRA-DEN-CLOSE-BRF-2026-008 v0.1 とは別文書。

## Denton の FR-318 指定の訂正とパックへの解除

- 初回の3群は Chill intake（CH-327、3月27日、指定011 v1.0 の3月26〜27日）、Dry stores（DR-330、3月30日、指定012 v1.0 の3月30日のみ）、Packaging（PK-331、3月31日、指定013 v1.0 の3月30〜31日）。指定書番号の前半は DPF-SF-COV-2026-、初回票は DPF-GRNI- に受領参照を続けた v1.0、署名者はいずれも Lewis Bennett。
- Frozen intake（FR-318）は元の対象日が3月31日。DPF-GRNI-FR-318 v1.0 は Lewis が4月2日に署名したが、当初の指定 DPF-SF-COV-2026-014 v1.0 の証憑対象期間は4月1〜3日。4月8日に Hannah が4群の初回票と指定の許可済み抜粋を渡した。
- HRA-DEN-CLOSE-COV-2026-001 は Neha の4月9日 v0.1 で4群中 Gap 1件、4月10日 v1.0 で現行指定の Gap 0件。指定期間の始点・終点を含めて元の対象日と突き合わせる。書面照会は HRA-DEN-CLOSE-EV-2026-003 v1.0。
- 4月9日11:30に Angela・Nicholas・Neha・Hannah・Lewis・Martin が確認し、Angela が口頭了解で進める案を退けた。14:30に Hannah と Martin が保留を読み合わせ、次の証憑確認は4月10日09:30とした。
- DPF-SF-COV-2026-014 v1.1 は Angela が4月9日14:12に発行。証憑対象期間は3月31日〜3月31日、FR-318 のみ。発行以後に行う新たな署名に適用し、初回票の署名を遡って有効にしない。
- DPF-GRNI-FR-318 v2.0 は Lewis が4月10日09:12に電子署名し09:19に送付。対象日は3月31日、内訳の受領参照と数量は FR-318A 24 cases、FR-318B 16 cases、FR-318C 12 cases（計52 cases）。Hannah の照合表では各明細が受領記録と一致する。
- 4月10日 Hannah が09:32に v2.0 の対象日・受領参照・署名を検証、10:26に在庫照合を完了（SF-CHK-318）、10:42に Martin に保留解除を連絡。Martin は10:49に受領と表示更新を返信した。旧票 v1.0 は失効、パックで参照する票は v2.0。
- 4月17日10:00の読戻しでは Neha・Hannah・Martin が、受領参照・版・完了控えの組で使用票を確認。4月24日の保管確認で Angela は指定書、Hannah は両版と完了控え、Martin はパック受渡し記録を持つこととした。

## Denton の3月締め当番・差替えのメール

- Neha は neha@holt-reeves.example、Hannah は hannah.mercer@denton-prepared-foods.example、Lewis は lewis.bennett@denton-prepared-foods.example、Martin は martin.shaw@denton-prepared-foods.example。Angela と Nicholas は既出のアドレスを使う。
- 新規。3月23日09:14 GMT Angela→Nicholas「Stock cover for the March close」、添付なし。3月26日10:11 GMT Angela→Nicholas（Cc Neha）「March close duty guidance」、当番要領 PDF。
- 新規。4月8日14:16 BST Hannah→Neha（Cc Angela、Nicholas）「March GRNI cover index」、4群の初回受領抜粋 CSV。
- 照会の順。4月9日09:34 BST Neha→Hannah（Cc Angela、Nicholas）「Cover for Frozen intake on 31 March」、照会票 DOCX。10:02 Hannah→Neha（同じ Cc）「Re: Cover for Frozen intake on 31 March」、元メールを引用、添付なし。
- 新規。4月9日14:21 BST Angela→Hannah・Lewis（Cc Martin、Neha、Nicholas）「Direction for Frozen intake」、訂正指定 PDF。4月10日09:19 BST Lewis→Hannah（Cc Angela、Neha、Nicholas）「Signed replacement for FR-318」、署名済み差替え PDF。
- 解除の順。4月10日10:42 BST Hannah→Martin（Cc Angela、Neha、Nicholas）「Release of the Frozen intake hold」、SF-CHK-318 の照合完了控え XLSX。10:49 Martin→Hannah（同じ Cc）「Re: Release of the Frozen intake hold」、元メールを引用、添付なし。
- 新規。4月15日10:27 BST Nicholas→Angela・Martin（Cc Hannah、Neha）「Stock cover readback papers」、当番席用 PDF と4群の期間照合 XLSX v1.0 の2点。
