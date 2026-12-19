# Melissa Watkins の文書の型

Bennett Cell Evaluation Inc の Cell Evaluation Laboratory が、非臨床の測定評価で使う英語の書式。Office の型は通常の DOCX・XLSX・PPTX として開き、別名で保存する。管理番号、本文、日付、人名、明細は原稿とファイル計画の値を入れる。日付は Philadelphia の現地日付（America/New_York）で、文書では `Jul 11, 2024`、機器出力などの交換用データでは元の記録形式を使う。

## 社内の型

| 型の名前 | 組織・作成者と用途 | ファイル名 | 見た目 |
|---|---|---|---|
| Study plan | Bennett、Melissa Watkins が計画を起こし、Robert Nguyen が承認する。計画草案と承認版の PDF に使用 | `bennett-study-plan.docx` | US Letter 縦。表紙なし。共通ヘッダと4節で、設計・基準・承認の場所が固定 |
| Findings review | Bennett、Melissa が集計結果、培養日別・保存時間群別の解釈、次の提案を説明する | `bennett-findings.docx` | US Letter 縦。表紙なし。初見と群別確認を別の見出しに置き、根拠表の見出しを次ページにも出せる |
| Laboratory review minutes | Bennett、Melissa が Robert・Lauren らとの検討で照合した記録、判断、担当を残す | `bennett-lab-minutes.docx` | US Letter 縦。表紙なし。会議・参照記録・判断・対応の4節と横罫の対応表 |
| Laboratory records | Bennett、Melissa、Lauren、Anthony が測定値・集計・装置履歴・照合根拠を記録する。用途別のシートは Excel 節を参照 | `bennett-laboratory-records.xlsx` | US Letter 横。円環の社章、淡藤の管理欄、アイリス色の7列見出し。各頁に管理欄と見出しを反復 |
| Grant budget | Bennett、Melissa が費目ごとの積算と次期予算の配分案をまとめ、Joseph Fernandes が費用の出典を照合する | `bennett-funding-budget.xlsx` | US Letter 横。Cost detail と Allocation comparison の2書式。円環の社章、淡藤の管理欄、アイリスの反復見出し。USD は右寄せ、参照を右隣に字下げして表示 |
| Laboratory director briefing | Bennett、Melissa が Robert に基準・初回測定・再集計・再試験の提案を説明し、Angela との共同検討では図と改稿箇所を並べる | `bennett-director-brief.pptx` | 16:9。濃い紫の左帯、上部の小さな社章、下部の細線を共有するマスターと5つのレイアウト |
| Joint report | Bennett、Melissa が組版して Caldwell の Angela Price に共同検討用の報告を渡す | `bennett-joint-report.cls` | US Letter 縦。表紙なし。Bennett の社章、淡藤の管理欄、アイリス色の番号付き節見出しと図番号。左下に JOINT REPORT、右下にページ番号 |
| Measurement work sheet | Bennett、Lauren Brooks が測定日と原記録の参照情報を作業票に記録する。Lab-book のスキャン PDF の台紙に使用 | `bennett-bench-record.cls` | US Letter 縦。共通ヘッダ、淡藤の記録欄、アイリス色の反復見出し付きの一覧。左下に記録種別、右下にページ番号 |
| Laboratory safety record | Bennett、Katherine Choi と Melissa が保管巡回の所見と研修の出席をそれぞれ紙で記録する | `bennett-safety-record.cls` | US Letter 縦。Bennett の社章と淡藤の管理欄。巡回は開封日と所見、受講記録は署名と日付。アイリスの表見出しは続頁に反復 |
| Quality hold notice | Bennett、Anthony Mendoza が保留範囲と配布・解除条件を通知する | `bennett-hold-notice.cls` | US Letter 縦。Bennett の共通ヘッダを継承し、発効日時・発行者・配布先を淡藤の枠に置く。フッタは QUALITY NOTICE |
| Quality deviation report | Bennett、Anthony が逸脱の根拠・採否・原記録の保管先を確定して発行する | `bennett-deviation-report.cls` | US Letter 縦。共通ヘッダとアイリスの節見出し。文書番号・判定日・発行者・状態を淡藤の枠に置く。左下は QUALITY DEVIATION REPORT、右下はページ番号 |
| Quality confirmation | Bennett、Anthony Mendoza が測定集計の照合結果と確認範囲を発行する | `bennett-quality-confirmation.cls` | US Letter 縦。Bennett の社章・節見出し、淡藤の番号・確認日・確認者・ラン欄、QUALITY CONFIRMATION とページ番号のフッタ |
| Laboratory operating decision | Bennett、Melissa が作成し、Robert が承認した業務上限、判断根拠、適用範囲を発行する | `bennett-operating-decision.cls` | US Letter 縦。共通ヘッダ、アイリスの節見出し、淡藤の番号・決定日・作成者・承認者欄。左下は LABORATORY OPERATING DECISION、右下はページ番号 |
| Research administration expense worksheet | Bennett、Melissa の費目振分けと Joseph Fernandes の原明細照合に使う手記入用紙 | `bennett-expense-check.cls` | US Letter 縦。研究事務名入りの Bennett 共通ヘッダ、淡藤の出張者と出張参照欄、手書き用の記入線 |

## 社外から受け取る型

| 型の名前 | 組織・作成者と用途 | ファイル名 | 見た目 |
|---|---|---|---|
| Calibration service record | Mason Laboratory Maintenance、Christopher Medina が校正・点検の記録を発行 | `mason-service-record.cls` | US Letter 縦。Liberation Mono、墨色 `#26291F`、オリーブ `#515A34`、紙色 `#F0EDDF`。三段の白いゲージと大文字の社名を反転帯に置き、管理欄を3行に分ける |
| Interlaboratory comparison note | Caldwell Assay Services、Angela Price が測定の相互比較所見を Melissa に送付 | `caldwell-comparison-note.cls` | US Letter 縦。Liberation Serif、濃紺 `#18354B`、青緑 `#1B6473`、淡青 `#E7F1F2`。菱形の社章と社名を中央に置き、件名と識別番号を細罫の下に配置 |
| Medium preparation certificate | Fairmont Culture Materials Inc、Deborah Sanders が供給側の培地証明書を発行 | `fairmont-medium-certificate.cls` | US Letter 縦。Liberation Sans、墨色 `#282D29`、赤錆色 `#923C24`、淡い砂色 `#F5E7D7`。高さの違う3本の矩形と社名を左上に置き、赤錆色の横罫・節見出し、砂色の証明書管理欄を使う |
| Supply record | Fairmont Culture Materials Inc、Deborah Sanders が調製原簿の写し・対象出荷行・返品承認・受領控えを提出 | `fairmont-supply-record.cls` | US Letter 縦。証明書と同じ社章・赤錆色と砂色を使い、SUPPLY RECORDS の行と文書ごとの表題、参照番号・記録日・発行者欄を置く |
| Applicant budget guidance | Whitmore Science Fund、Monica Robinson が費目の説明と改訂提出物を申請者に案内する | `whitmore-budget-guidance.cls` | US Letter 縦。右上に二重のアーチと社名、金色の横罫、左に大きなセリフ体の表題。本文は Liberation Serif、社名・管理欄・フッタは Liberation Sans。深緑 `#1D5748`、墨緑 `#293A31`、金 `#AD843F` |
| Forum program notice | Cell Measurement Research Forum の事務局 Justin Serrano が募集・提出・口頭枠の扱いを案内する | `forum-program-office.cls` | US Letter 縦。Liberation Sans、濃青の事務局名と見出し、その下の赤橙の横罫。表題の下に発行日と担当者、フッタに団体名と頁番号 |
| Harrow Quay guest records | Harrow Quay Hotel のフロントが宿泊者に渡す宿泊明細とカード利用控え | `harrow-quay-folio.cls` | 宿泊明細は US Letter 縦で深緑の細罫と税別明細、カード控えは狭幅・単色・等幅文字の原票を切り出す |
| Estrel Rail passenger receipt | Estrel Rail の発券窓口が旅客に渡す区間・有効期間・運賃の控え | `estrel-rail-receipt.cls` | US Letter 縦。紺の発行元名と銅色の横罫、乗車区間の表、旅程単位の運賃欄 |

Mason は `MLM-YYYY-MMDD-SV-NNN`、Caldwell は `CAS-YYYY-MMDD-CMP-NNN`、Whitmore の費目説明は `WSF-YYYY-MMDD-BUD-NNN`。年月日には発行日、連番には発行側の番号を使う。Caldwell の宛先は管理欄の直後に置く。

Fairmont の型の標準採番は `FCM-YYYY-MMDD-COC-NNN`。発行済みの証明書は原記録の番号が優先する。2025年2月4日発行の4通には `FM-250204-17`、`FM-250204-18`、`FM-250204-19`、`FM-250204-20` を使う。PDF の Certificate no.、Bennett の照合表、差戻しのメールでも同じ番号を転記する。発行日と調製日はそれぞれの欄に入れる。CSV や写真は取得元の形式と対応する日付を保つ。

Forum の募集要領は `\ForumNotice{title}{issued date}{program contact}` の後、`\ForumSection{heading}` で募集内容、提出方法、口頭枠の連絡を組む。連絡先が原稿にある場合は提出方法の節に記す。

### Forum 出張精算

- 登録明細は Forum program notice の同じヘッダを使い、登録番号・参加者・所属、登録費と USD 合計、会期と口頭枠を組む。
- 宿泊明細は `\HarrowFolio{folio}{issued}{guest}{stay}` と `HarrowCharges` で宿泊日別の室料・税・金額を組み、明細の後に請求合計・カード利用額・宿泊明細の残高を置く。カードの紙の控えは `\HarrowCardSlip{printed lines}` の狭幅部分を切り出してから `bin/scan` に通す。
- 鉄道の控えは `\EstrelReceipt{booking}{issued}{passenger}` と `EstrelJourney` で往路と復路の有効期間を分け、運賃は表の下に予約単位で表示する。
- 振分け紙と Joseph の確認紙は `\BennettExpenseSheet{title}{traveler}{trip reference}` と `\BennettExpenseBlank{field}` で原稿にある項目だけを印刷し、手書きで記入してスキャンする。
- 照合ブックは Laboratory records の `Equipment review` シートの書式を使い、管理欄・社章・反復見出しを保つ。完成版は `Receipt detail` と `Itinerary` の各シートに実際の列見出しと明細を入れ、USD の入力・計算列を右寄せにする。宿泊日別内訳を合計する範囲では宿泊明細の総額を別行で再加算せず、カード控えの記載額と計上額を区別する。各シートのフッタは左に `RESEARCH ADMINISTRATION`、右にページ番号を置き、印刷範囲を実際の範囲に揃える。

## Bennett の共通書式

- 社章は円環と2つの点を社名と組み合わせる。Liberation Sans を使い、本文とタイトルは濃紫 `#362742`、罫線と強調はアイリス `#765387`、管理欄や集計の淡色は `#F2EAF3`。濃色の表見出しには白字を使う。
- 文書番号は `BCE-CE-YYYY-TYP-NNN-Rnn`。種別は計画 `PLN`、所見 `REV`、議事 `MIN`、集計・照合表 `TBL`、説明資料 `BRF`、共同報告 `RPT`、作業票 `LAB`、保留通知 `HLD`、逸脱報告 `DEV`、品質確認 `QCF`、業務上の決定 `DEC`。年と種別内の3桁連番で起票し、版は `R00` から始める。同じ文書の改訂では連番を引き継いで版を進める。

### Word

- `Normal` は 10.5 pt、`Title` は 24 pt、`Heading 1` は 13 pt、`Heading 2` は 11 pt。タイトルの下に `Caption` で番号・日付・氏名・状態を1段で置き、各節見出しの下に `Normal` で本文を入れる。承認 PDF は承認済み DOCX の版を `bin/office-pdf` で書き出す。
- 表が必要な箇所にだけ `Bennett Evidence` で作る。見出しは `Bennett Table Heading` とアイリスの塗りで、先頭行を反復見出しにする。例の3列は 0.64 / 1.95 / 4.31 in。番号は `Bennett Table Number` で右寄せ、直後の文字列は `Bennett Table After Number` で左寄せ・左 0.13 in、残りの文字列は `Bennett Table Text`。数値列を増やす場合も同じ組合せを使う。行をページ途中で分割しない設定にする。Word のページ番号フィールドはフッタにある。
- 施設間の照合所見では Findings review の日別確認見出しを `Pair-level reconciliation` に変更し、判断の記録には Laboratory review minutes を使う。

### Excel

各ブックのテーマ、既定の `Normal`、見出し、管理欄の入力セル、明細の名前付き書式に Bennett の配色と Liberation Sans を使う。

研究記録には `bennett-laboratory-records.xlsx` を開く。作成する文書を別名保存してから必要なシートだけを残し、明細と集計を追加する。使用するシートを題名に合わせて改名する場合は、集計式に改名後のシート名を使う。予算には `bennett-funding-budget.xlsx` を開く。どちらも明細を持たない型で、管理欄と列見出しは1〜7行、明細は8行目から。

Laboratory records の文書プロパティの「タイトル」は空欄。完成ブックにタイトルを付ける場合は、表紙に相当するシートの A2 に合わせて設定する（openpyxl では `workbook.properties.title = sheet["A2"].value`）。複数シートを使う場合はブック全体の表題を設定する。保存後に開き直し、タイトルを空欄のまま保存したか、設定した表題が入っているかを確認する。

| 研究記録のシート | 使う場面 |
|---|---|
| `Run summary`、`Run readings` | 単一ランの集計と明細、培地交換間隔の判断と追跡、9月再試験の日別・条件別集計と明細 |
| `Culture date` | 培養日を起点に条件別の件数や率を比較 |
| `Equipment review` | 校正履歴・実稼働時間・点検予定の確認 |
| `Matched samples` | 施設間の試料照合と濃度帯別の比較 |
| `Sample disposition` | 保存時間試験の試料別採否と根拠 |
| `Group summary`、`Eligible readings` | 採否確定後の群別母数・測定値・基準比 |
| `Figure register` | 図・凡例・母数と原稿の照合 |
| `Certificate check` | 培地証明書と調製記録の日付照合 |


#### 装置レビュー

1. A2 に表題、B4 に正式な文書番号、E4 に作成者、B5 に実日付（表示形式 `mmm d, yyyy`）、E5 に装置タグを入れる。管理欄の結合と書式を保つ。7行目の見出しは原稿に合わせ、使わない列の見出しは消す。明細は8行目から追加し、日付は `Bennett Date`、右揃えの数値は `Bennett Number`、率は `Bennett Percent`、記録番号や所見は左インデント付きの `Bennett Text` を使う。
2. 校正履歴の見出しは A:G の順に Visit date、Visit type、Service record、As-found、As-left、Result、Note。D・E は `Bennett Number` を適用してから表示形式を `+0.00;-0.00;0.00` にし、F の判定は原稿の基準で計算する。明細行は32 ptを目安にする。校正偏差は合算せず、最終明細の直後の A:G を結合し、`Bennett Note` で基準点・偏差の単位・許容帯を記す。対象外の旧記録は注記に記す。
3. 稼働明細は A:G の順に Period start、Period end、Source record、Active min、Active hours、Use category、Scope note。A・B は実日付、D は原記録の整数分、E は同じ行の D を60で割る式（例 `=D8/60`）。書式適用後に D を `#,##0`、E を `#,##0.0` にする。明細行は30 ptを目安にする。
4. 明細全体の合計を載せる場合は、最終明細の直後に1行作る。その行の A:B を結合し、A に「Total active use」、G に集計範囲を記し、A・C・F・G に `Bennett Total Label`、D・E に `Bennett Total` を適用する。D は実際の明細だけを合計（33行目が最終明細なら `=SUM(D8:D33)`）し、E は同行の D を60で割る。書式適用後に D を `#,##0`、E を `#,##0.0` にする。合計行は32 ptを目安にする。注記は次の行の A:G を結合して `Bennett Note` を適用する。
5. 2期間を比較する場合は、月別明細と別の `Period comparison` シートを作る。型のシートを複製し、社章も複製して両シートの管理欄を埋める（複製時に画像が引き継がれない場合は、同じ型から社章を再挿入する）。月別明細のシート名を `Monthly use` とする。集計シートの A7:G7 は Period start、Period end、Calendar days、Active min、Active hours、Change (%)、Scope。8行目を基準期間、9行目を比較期間にし、A・B に両端を含む実日付、C に日数（例 `=B8-A8+1`）、D に対象期間の明細の合計（b006 の例は `=SUM('Monthly use'!D8:D10)` と `=SUM('Monthly use'!D11:D13)`）、E に同じ行の D を60で割る式、G に基準・比較の別を入れる。A・B・G に `Bennett Total Label`、C:F に `Bennett Total` を適用し、適用後に A・B は `mmm d, yyyy`、D は `#,##0`、E は `#,##0.0` にする。F8:F9 の値は空欄にする。
6. 集計シートの10行目に差分を置く。A:B を結合して A に「Change vs. baseline」、G に分母の期間を記し、A・C・G に `Bennett Total Label`、D:F に `Bennett Total` を適用する。D に `=D9-D8`、E に `=E9-E8`、F に `=IF(E8=0,"",E10/E8)` を入れ、書式適用後に D は `+#,##0;-#,##0;0`、E は `+#,##0.0;-#,##0.0;0.0`、F は `+0.0%;-0.0%;0.0%` にする。8〜10行目は32 ptを目安にする。11行目の A:G を結合し、`Bennett Note` で集計対象・除外・開始と終了の日付の扱いを記す。b006 では各92日で 14,400 分（240.0 h）と 17,568 分（292.8 h）、差分は +52.8 h、基準期間比の変化は +22.0%。
7. 各シートの印刷範囲を A1 から最終使用列・行までに更新する。US Letter 横で横1ページ、縦は必要なページ数、1〜7行を各ページで反復する。複製したシートにも、左に `LABORATORY RECORD`、右に `Page &P / &N` の印刷フッタを引き継ぐ。結合した注記は28 ptを目安にし、管理欄・明細・集計も折返しに合わせて高さを調整する。数値列の右隣の文字列には `Bennett Text` または `Bennett Total Label` の左インデントを維持する。

#### 培養日別集計

1. `Culture date` の B4:C4 に文書番号、E4:G4 に作成者、B5:C5 に現地でのレビュー日、E5:G5 に指標と単位を入れる。B5 には実日付を入力し、型の表示形式 `mmm d, yyyy` を使う。結合範囲の左上セルを使う。番号欄は結合幅32と行高30 pt、折返し設定を持つ。A7:G7 は `Bennett Header`。条件列の表示名は原稿に合わせる。必要なら同じ管理欄・印刷設定を持つシートを複製し、別の指標を載せる。
2. 明細を8行目から必要数だけ作る。Aの通し番号と C:F の整数は `Bennett Number`（右寄せ・インデント1）、B の実日付は `Bennett Date`（左寄せ・インデント1）、G の注記は `Bennett Text`（左寄せ・インデント1）。この余白で A/B と F/G の境界を離す。率は比率値を `Bennett Percent` で表示する。行高は短い注記で26 ptを目安にし、折り返す行だけ広げる。件数を比較する場合は F を条件別件数の行合計とする。率や CV の横断集計は、分子・分母や基礎データから求める。
3. 集計が必要なら最終明細の直後に A:B を結合してラベルを入れ、A・G に `Bennett Total Label`、C:F に `Bennett Total` を使う。件数表では各列に明細範囲の `SUM` を入れる。注記がある場合は次の行の A:G を結合し、`Bennett Note` を適用する。集計行は32 pt、1行で収まる注記は28 ptを目安に、折返しに合わせて広げる。
4. 印刷範囲は A1 から実際の最終行の G 列まで。左2列と先頭7行を固定し、印刷では1〜7行を反復する。横幅を1ページに合わせ、縦方向は必要なページ数を使う。印刷プレビューで最終明細、集計、注記が同じページに載ることを確認する。分かれるときは、A:G が横1ページに収まる固定倍率に切り替え、最終明細を含む末尾のまとまりの直前に横改ページを入れる。タイトル行の反復を維持し、再度プレビューで確認する。短い表と複数ページの表で番号と日付の全文、隣接欄と続きの見出しも確認する。

#### 施設間照合

1. `Matched samples` の B4:C4 に文書番号、E4:G4 に作成者、B5:C5 にレビュー日、E5:G5 に測定単位を入れる。結合左上の B4、E4、B5、E5 を使う。日付は実日付とし、表示形式を `mmm d, yyyy` にする。A7:G7 はアイリス色の `Bennett Header`。
2. 対応 TSV を参照し、8行目から1組につき1行追加する。A は組番号に `Bennett Number`、B と D は各施設の原記録 ID に `Bennett Text`、C と E は各施設の測定値に `Bennett Measurement`、F と G は照合状態・参照注記に `Bennett Text`。ID は文字列で保持する。数値書式は右寄せ、文字書式は左寄せで各1文字分のインデントを持つ。測定値は小数2桁で表示し、元記録に応じて表示桁数を調整する。明細は36 ptを目安にし、注記の折返しに合わせて行高を調整する。
3. 集計が必要な場合は最終明細の直後に置く。A:B を結合し、A・D・G に `Bennett Total Label`、C の照合件数に `Bennett Total`、E・F の施設間差と基準に `Bennett Summary Percent` を使う。F列の照合済み状態を `Matched` とした表の集計例は `=COUNTIF(F8:F25,"Matched")`（18組の明細）。2025年1月16日の施設間差と基準は、確認済みの比率値 `0.082` と `0.10` を別々に入れる。Gに両欄の意味を記す。次の行を A:G で結合し、比較対象や適用範囲を `Bennett Note` で記す。集計行32 pt、注記行28 ptを目安に、全文が見える行高にする。
4. 印刷範囲は A1:G の実際の最終行までに更新する。型の US Letter 横・固定倍率80%・反復行1〜7を維持する。Excel の拡大縮小印刷では「拡大/縮小」を使う。openpyxl では `fitToPage=False` と `scale=80` を維持し、改ページの直前の行番号を `Break(id=…)` で追加する。36 pt の明細を使う場合、3組は改ページなし、18組は10組目（17行目）の後、30組は10・20組目（17・27行目）の後で改ページする。最後の明細ページに集計行と注記を収める。行高・明細数・集計の段数を変える場合は、印刷プレビューで末尾のまとまりが分かれない位置まで直前の改ページを早める。管理欄4項目、A/B・C/D・E/F の列境界、続頁の見出しを全ページで確認する。
5. 2026年の改訂法比較では、明細シートの集計値・単位を原稿の差の定義に合わせて表示する。濃度帯別集計は、空の型を複製して `By concentration band` を作り、社章・管理欄・印刷設定を引き継ぐ。A7:G7 に `Bennett Header` で Band、Bennett interval、Matched pairs、Bennett mean、Caldwell mean、Mean difference、Review status を置く。8行目から実際の濃度帯を1帯1行で作り、A・B・G に `Bennett Text`、C に `Bennett Number`、D:F に `Bennett Measurement` を使う。行高は36 ptを目安にする。B列の判定元・帯の境界は原稿で確定したものに合わせ、同じ範囲条件で C に件数、D・E に各施設の平均を計算する。原稿が絶対差を指定する場合はペア別絶対差から集計する。F に差を表示する。最終帯の直後に A:B を結合して全体行を置く。A・G は `Bennett Total Label`、C:F は `Bennett Total` とし、D:F は小数2桁に変更する。全体行は30組を対象として求め、次行の A:G を結合し `Bennett Note` で単位と差の向き・定義を記す。低濃度帯の確認状況は G に記載し、数値の右隣に `Bennett Text` または `Bennett Total Label` の字下げを保つ。帯別シートは A1:G の実際の最終行までを印刷する。見本の数値・帯境界は組版確認用。

#### 単一ランの再現性

1. `Run summary` と `Run readings` の B4、E4、B5 に正式な文書番号、作成者、確認日を記す。日付は実日付とする。E5 には順に、ラン識別子と元 CSV のファイル名を入れる。管理欄の結合を保つ。
2. `Run readings` は8行目から CSV の行を入力する。A は通し番号（`Bennett Number`）、B は原記録 ID（`Bennett Text`）、C は測定値（`Bennett Measurement`）、D は実日付（`Bennett Date`）、E:G はラン・確認状況・注記（`Bennett Text`）。数値と右隣の日付・文字のインデントを保ち、行高30 ptを目安に全文が読める高さにする。CSV が全測定行の原記録で、集計対象は原稿に従う。
3. `Run summary` の8行目を1ランの集計行とする。A、G は `Bennett Total Label`、B は `Bennett Date`、C は `Bennett Total`、D・E は `Bennett Total` を適用して表示形式を順に `0.0` と `0.00` にし、F は `Bennett Summary Percent`。全24行が対象であれば C:E は `'Run readings'!C8:C31` を `COUNT`、`AVERAGE`、標本標準偏差の場合は `STDEV`（Excel の `STDEV.S` と同じ標本標準偏差）で参照する。CV は丸め前の標準偏差を平均で割り、D は小数1桁、F は小数1桁の百分率で表示する。G に確認記録を記す。集計行は36 ptを目安にし、注記は次行の A:G を結合し `Bennett Note` で適用範囲を記す。
4. 両シートとも印刷範囲を A1:G の実際の最終行に合わせる。US Letter 横・固定倍率78%・反復行1〜7を維持する。24行の見本は明細12行目（シートの19行目）の後に横改ページを入れる。短い明細の場合は改ページなし。折返しに合わせた行高で、管理欄と明細末尾の注記を印刷プレビューで確認する。

#### 保存時間試験の採否

1. `Sample disposition` の B4、E4、B5、E5 に文書番号、作成者、レビュー日、試験名を入れる。日付は実日付にして `mmm d, yyyy` で表示する。左上セルからそれぞれ B4:C4、E4:G4、B5:C5、E5:G5 の結合範囲に表示される。
2. 8行目から、照合対象の試料ごとに1行を追加する。A は通し番号、B は受渡し票の参照、C は予定群の時間（時）、D は記録どおりのラベル、E は原データの行識別子、F は採否、G は根拠の参照とする。A・C は `Bennett Number`（右インデント1）、B と D:G は `Bennett Text`（左インデント1）。ラベルと識別子は文字列で保持する。行高は34 ptを目安に、注記が折り返す行を広げる。採否は判定済みなら `Eligible` または `Excluded` とし、途中の版で判定待ちの行は `Pending` と明記する。
3. 集計する場合は最終明細の直後に見出しを追加する。A:B を結合して `Scope`、C:G に `Planned`、`Listed`、`Eligible`、`Excluded`、`Review basis` を入れ、`Bennett Header` を適用する。次の行も A:B を結合して集計範囲を書き、A・G に `Bennett Total Label`、C:F に `Bennett Total` を適用する。C は計画の件数、D は対象範囲の通し番号の `COUNT`、E・F は同範囲の採否列を `COUNTIF` で数える。群別の集計では予定時間と採否を条件に `COUNTIF` または `COUNTIFS` を使う。判定待ちがある版ではその件数も注記する。注記は次の行の A:G を結合して `Bennett Note` を適用する。
4. 印刷範囲は A1:G の実際の最終行までとし、US Letter 横で幅を1ページに合わせる。1〜7行を各ページに反復する。少数行と全行の見本で管理欄、A/B・C/D の間隔、続頁の列見出し、集計と注記を確認する。

#### 保存時間群別の解析

1. `Group summary` と `Eligible readings` の両方で、B4 に文書番号、E4 に作成者、B5 にレビュー日、E5 に参照した解析用抽出表の名前を入れる。B5 は実日付を `mmm d, yyyy` で表示する。各入力欄は結合の左上セルを使う。
2. `Eligible readings` の8行目から、確定した解析対象 CSV の各行を転記する。A に通し番号、B に原データ行 ID、C に数値の保存時間（0、24、48）、D に照合済みラベル、E に数値の測定値（ng/mL）、F に測定日、G に受渡し記録の参照を入れる。A・C は `Bennett Number`、B・D・G は `Bennett Text`、E は `Bennett Measurement`、F は `Bennett Date`。数値とその右隣の文字・日付は各1文字分のインデントを使い、行高は34 ptを目安に全文が見えるよう調整する。原データ行 ID の重複、空の測定値、対象外の行がないことを確認する。
3. `Group summary` の8〜10行目に 0・24・48 時間の順で置く。A・C に `Bennett Number`、B・G に `Bennett Text`、D に `Bennett Measurement`、E に `Bennett Percent`、F に `Bennett Change` を適用し、行高は33 ptを目安にする。C は `COUNTIF` で時間群の件数、D は `AVERAGEIF` で同じ群の平均。例えば明細が8〜41行なら、C8 は `=COUNTIF('Eligible readings'!$C$8:$C$41,A8)`、D8 は `=IF(C8=0,"",AVERAGEIF('Eligible readings'!$C$8:$C$41,A8,'Eligible readings'!$E$8:$E$41))`。E8 は `=IF(OR(C8=0,$C$8=0,$D$8=0),"",D8/$D$8)`、F8 は `=IF(ISNUMBER(E8),E8-1,"")`。同じ式を9・10行目へコピーし、明細の絶対参照の末尾は実際の最終明細行に合わせる。比率と変化率は丸め前の平均から計算する。0時間平均を基準に、48時間群の基準比82%と変化率−18%を区別して示す。
4. 群別表の直後に A:B を結合し、`Bennett Total Label` で `Total eligible`、C に `Bennett Total` で `=SUM(C8:C10)`。集計行は30 ptを目安にする。注記がある場合は両シートとも最終行の次に A:G を結合して `Bennett Note` を適用し、折返しに応じて行高を調整する。両シートの印刷範囲を A1 から G列の最終使用行までに更新する。US Letter 横で横1ページ、縦は必要なページ数、1〜7行を各ページに反復する。両シートの印刷フッタは左に `LABORATORY RECORD`、右に `Page &P / &N` を維持する。

#### 図・凡例と本文参照の照合

1. `Figure register` の B4 に照合表の正式番号、E4 に作成者、B5 に現地レビュー日、E5 に照合する報告の正式番号と版を入れる。B5 は実日付で `mmm d, yyyy`。型の結合範囲と管理欄の書式を使う。
2. 8行目から、図・パネル・系列ごとに必要な行を作る。A は図と系列、B は表示値 CSV または元表と必要な範囲、C は解析母数、D は表示単位、E は実際の凡例、F は本文の節・図番号、G は採否や母数の根拠を入れる。C は `Bennett Number`、A・B・D:G は `Bennett Text` を使う。C の右寄せと D の左インデントを保つ。行高は36 ptを目安に、折返しに合わせて調整する。
3. 図をまたいで同じ試料を使う場合、各行の母数を足すと重複する。集計が必要な場合は、重複のない対象に限定し、最終明細の直後に A:B を結合して集計範囲を記し、A・D:G に `Bennett Total Label`、C に `Bennett Total` を適用する。注記は最後の行の下で A:G を結合し、`Bennett Note` を適用する。注記行は30 ptを目安にする。
4. 印刷範囲は A1 から G 列の最終使用行まで。US Letter 横、固定倍率80%、反復行1〜7を維持する。36 pt の15明細行の見本では、9行目の明細の後で改ページする（openpyxl の `Break(id=16)`）。必要に応じて図のまとまりや末尾の注記の位置に合わせて改ページを動かす。管理欄、C/D の境界、続頁の列見出し、最終明細と注記を全ページで確認する。

### PowerPoint

`BCE Cover` は題名と番号・日付・作成者を配置する。番号・日付・作成者のプレースホルダーは濃紫 `#362742` を継承する。`BCE Heading and Body` は見出しと本文、`BCE Two Columns` は全体と培養日別などを並べる用途。 `BCE Evidence Table` は表用プレースホルダーと下部の出典欄、`BCE Figure and Caption` は左側に画像、右側に説明を入れる。表はアイリス塗り・白字の見出し、濃紫の本文、必要な集計行だけ淡藤で示す。数値列は右寄せで、続く文字列セルには左余白を約 0.2 in とる。図には測定母数、凡例・単位、出典を必要に応じて入れる。日付は表紙の管理欄に記録する。スライド番号はフッタ右端の罫線下に置き、マスターの番号欄（左11.77 in、上6.96 in、幅0.96 in、右寄せ）を5つのレイアウトで継承する。成形時はスライド番号を有効にする。プログラムで成形する場合は、レイアウトの番号プレースホルダーをスライドに追加し、番号フィールド（`slidenum`）に実際のスライド番号を入れる。

図のプレースホルダーは幅 7.25 in、高さ約 3.02 in（12:5）。12:5 の PNG（例 840×350 px）は左の画像枠にそのまま挿入する。別の比率の画像は、PowerPoint で画像を選び、［図の形式］→［トリミング］→［枠に合わせる］で全体を表示する。プログラムで `insert_picture` を使う場合は、元の画像が収まる 12:5 の白いキャンバスに中央配置してから挿入する。たとえば 640×360 px の画像は 864×360 px のキャンバスに左右 112 px ずつ余白を加える。右側の説明は別のプレースホルダーに入れ、レンダリングで図の両端と説明を確認する。

### TeX とスキャン

クラスを選んで本文の `.tex` を用意する。出力 PDF に `bin/stamp` で作成者と文書の日付を設定する。リポジトリ直下から実行する場合は `TEXINPUTS="$PWD/templates/p06-life-science-researcher:" bin/tex input.tex output.pdf` のように型の検索先を指定する。`input.tex` と生成物には作業先のパスを使う。

- Bennett は `\BennettRecord{title}{document no.}{measurement date}{recorded by}` の後に `\BennettSection{heading}` と本文を置く。受渡し票では `\BennettRecord[Handoff date]{title}{document no.}{handoff date}{recorded by}` を使う。`BennettBenchTable` は番号・参照・確認状況・所見の4列。実際の記録行だけ追加し、各行を `\\` で閉じる。番号と参照の間に 0.10 in の追加余白が入り、見出し行が改ページ時に繰り返される。Lab-book の紙記録は中身を入れてから `bin/scan` を使う。手書きとして扱う欄の描画は成形時に行う。
- Quality hold notice は `\BennettHoldNotice{title}{document no.}{effective date and time}{issued by}{distribution}` の後に `\BennettSection{heading}` で Scope、Handling、Review を組む。必要なら本文に日別の対象表を置く。
- Quality deviation report は `\BennettDeviationReport{title}{document no.}{decision date}{issued by}{status}` の後に `\BennettSection{heading}` で Occurrence and records reviewed、Disposition、Analysis and filing を組む。食い違った記載は原稿で確定した原記録の参照とともに置き、採否・原記録の保管先・解析対象への影響を記す。テキスト層付き PDF として保存する。
- Quality confirmation は `\BennettQualityConfirmation{title}{document no.}{review date}{reviewed by}{run}` の後に Records reviewed、Confirmation、Scope を `\BennettSection{heading}` で置く。参照した測定値・集計と、Anthony の確認対象、確認した値と基準への判定を記す。
- Laboratory operating decision は `\BennettOperatingDecision{title}{document no.}{decision date}{prepared by}{approved by}` の後に `\BennettSection{heading}` で Decision、Basis、Application を組む。承認された上限、群別母数と基準比、適用する業務と条件を記し、テキスト層付き PDF として保存する。
- Mason は `\MasonRecord{title}{service no.}{service date}{issued by}` と `\MasonSection{heading}` を使う。本文は左揃えで、左右 0.9 in の余白内で単語の間を使って折り返す。詳細を別ページに載せる場合は、ページ冒頭にサービス番号・装置識別・日付を再掲し、測定値を校正前・校正後に分ける。Caldwell は `\CaldwellRecord{title}{reference}{date}{from}` と `\CaldwellSection{heading}` を使う。

### 9月の再試験

- Plans の実施許可 PDF は Laboratory operating decision。管理欄の発行日は9月3日、決裁者は Robert。Decision に実施許可、Basis に仮押さえから進める根拠、Application に対象の2日と記録先を入れる。管理欄の引数は値だけとする。
- 日別の作業票は Measurement work sheet。管理欄は測定日と Lauren の氏名、本文は各日の培養日・受渡しと作業票の照合情報、原 CSV の識別子、紙記録の保管先。日付・作業時刻・原記録の参照は原稿に従い、記入した紙面を `bin/scan` に通す。CSV は装置出力の日付別、写真は Cultures の日付別とし、対応する培養日と受渡し情報は原稿で確認する。
- Plans の所見 DOCX は Findings review の4節を Records under review、Original readings、By date and condition、Review scope and limits に替え、管理行と各節本文を入れる。照合した24件の範囲と9月10日の1/12、12日の0/12を明記する。超過が片日にあったことまでを所見とする。PNG には該当する点を含め、母数、日付、閾値、出典を入れる。

#### 再試験の日別・条件別集計

1. Laboratory records（`bennett-laboratory-records.xlsx`）を別名で保存し、`Run summary` と `Run readings` を残して、順に `By day and condition` と `September readings` に改名する。両シートとも A2 の表題を替え、B4、E4、B5、E5 に正式な文書番号、作成者、現地レビュー日、対象を入れる。D5 は `Scope`。B5 は実日付とし、他の管理欄は結合の左上セルに値だけを入れる。
2. `September readings` の A7:G7 は No.、Full record ID、Result (ng/mL)、Measured date、Condition、Reported CV、Source CSV / row。単位は元出力に従う。8行目から1件につき1行を作り、A は `Bennett Number`、B・E・G は `Bennett Text`、C は `Bennett Measurement`、D は `Bennett Date`、F は `Bennett Percent`。原値・CV・全桁の測定IDを保持し、元の CSV と行を引けるようにする。CV は数値の比率で入れ、表示桁は元記録に合わせる。日付と条件を照合し、7月分とは別の24件を収録する。原出力が複数の測定値を持つ場合は CSV に全値を保持する。
3. `By day and condition` の A7:G7 は Measured date、Condition、Reviewed n、Above 15%、Within 15%、Above rate、Source。8行目から日別・条件別に並べ、各日の最後に `Day total` を置く。A は `Bennett Date`、B・G は `Bennett Text`、C:E は `Bennett Number`、F は `Bennett Percent`。日別計は B・G を `Bennett Total Label`、C:E を `Bennett Total`、F を `Bennett Summary Percent` に替える。C は `COUNTIFS` で日付と条件が合う行を数え、D は同じ条件に報告 CV が厳密に 15% より大きいことを加えて数える。日別計は日付だけで絞り、E は C−D、F は D÷C（C が0なら空欄）。明細の実範囲だけを参照し、欠けた CV、重複ID、日別の母数を集計前に照合する。ちょうど15%は範囲内で、率や日をまたいだ平均を個別判定に使わない。
4. 両シートとも明細30 ptを目安に折返しに合わせて広げ、数値の右隣の文字列・日付には左インデント1を維持する。最終行の次の A:G を結合して `Bennett Note` で注記を入れ、28 ptを目安に調整する。印刷範囲は A1:G の最終使用行まで。US Letter 横・固定倍率78%・反復行1〜7を保つ。24明細では12件目の後（`Break(id=19)`）で横改ページし、少数明細では改ページを追加しない。管理欄4項目、数値の隣の文字列、続きの見出し、最終明細と注記を全頁で確認する。

### 初回の施設間比較

Correspondence の送受信は EML、各施設の測定値は各自の CSV、両者の対応は TSV で保存する。Method-comparison の照合 XLSX は2つの原記録を参照できる形にし、図の PNG は原稿で確定した施設別の値と単位を使う。Angela の所見 PDF は Caldwell の型、Lab-share の討議 PPTX と決定 DOCX は Bennett の型で作る。2025年1月16日の判断は18試料の施設間差8.2%と基準10%の照合、および Robert による現条件での継続承認に限る。10月に保留した記録の処分は別の品質記録で管理する。

### 改訂法の施設間比較と A-24

4月14日の30組は Laboratory records の `Matched samples` を明細に使い、「施設間照合」の手順で `By concentration band` を作る。差の図は原稿の単位・差の定義・濃度帯ごとの母数を入れ、Angela の所見は Caldwell の型を使う。7月21日の A-24 は Bennett 単独の24試料で、Laboratory records の `Run readings` に Lauren の測定 CSV の明細と参照先を記し、`Run summary` で集計する。平均6.8 ng/mL・CV 9.4%と Anthony の確認範囲は Quality confirmation に記す。両案件の母数・確認状況はそれぞれの記録で管理する。Lab-book の作業票は Measurement work sheet を使い、スキャン・写真・観察メモを測定日で対応させる。

### 上清保存時間試験

Storage-study の計画は Study plan を開き、設計の節に 0・24・48 時間の各12試料を記す。Lab-book の受渡し票には Measurement work sheet を使い、管理欄のほかに引渡し側・受領側、原ラベルと受渡し記録の参照、押印・注記を載せる余白を本文に設ける。押印・注記を載せた紙面を `bin/scan` に通す。測定 CSV と試料対応 TSV は原記録の値・記載を保存し、Desktop の照合メモは TXT で残す。採否は Laboratory records の `Sample disposition` に記録し、Quality deviation report で確定した2件と根拠を指す。予定母数と解析対象数は別に記録する。

8〜10月の解析では、Laboratory records の `Eligible readings` に採用した明細を記録し、`Group summary` で確定した解析対象 12・11・11 件を群別にまとめる。比較図 PNG は同じ集計値を使い、0 h 基準と群別の解析対象数を明記する。Findings review の `Date-level review` は `Storage-group comparison` に変更し、結果・解釈・提案を分ける。室長向け説明には Laboratory director briefing を使い、採用された24時間上限と適用範囲は10月16日付の Laboratory operating decision に記す。結論は試験で確認した条件と承認範囲に限る。

### Angela 向け共同報告

- 編集用の本文 DOCX は Findings review の表題と節見出しを差し替え、番号・日付・作成者・確認先を管理行に置く。節と図の番号は組版稿と対応させ、図注には `Caption` を使う。赤字校正紙は対象版の該当ページに削除と修正指示を載せ、`bin/office-pdf` で出した紙面を `bin/scan` に通す。
- 組版 PDF は Joint report で `\BennettJointReport{title}{document no.}{revision date}{prepared by}{review recipient}` に続けて `\section` と `\subsection` を使う。図は `figure` 内に画像、`\caption`、`\label` の順で置き、本文から `\ref` で参照する。図注には表示単位、系列の解析母数と必要な除外注記を入れる。元の DOCX と同じ版を組む場合は同じ文書番号を使う。
- 図7枚を Laboratory records の `Figure register` で照合する。保存試験に基づく図では、0・24・48時間の解析母数12・11・11と除外2件（24時間・48時間に各1件）を該当する図注に反映する。保存の結論は評価した範囲の24時間以内に限定する。表示値 CSV には図で用いた単位と値を保持し、PNG に表示した系列を照合表からたどれるようにする。
- 共同検討には Laboratory director briefing の2段、表、図と説明のレイアウトを使い、旧記載と改訂後の文言や図注の変更を示す。Angela 宛て EML は照合した版と修正箇所を本文に記し、Caldwell が発行した相互比較所見がある場合は Caldwell の型を使う。

### 培地交換間隔の再評価

- Medium-exchange の追跡表は Laboratory records（`bennett-laboratory-records.xlsx`）を別名で保存する。`Run summary` と `Run readings` だけを残して、順に `Decision basis` と `Reading trace` に改名する。A2 の表題を差し替え、両シートの B4・E4・B5・E5 に正式文書番号・作成者・現地レビュー日・参照 CSV 名を入れる。D5 は `Source CSV`、B5 は実日付で表示形式 `mmm d, yyyy`。結合範囲と印刷フッタを維持する。
- `Reading trace` の A7:G7 を `Seq.`、`Interval (h)`、`Sample ID`、`Prep. date`、`Measurement round`、`Result`、`Source row / date` に替える。測定単位は原稿に従って Result 見出しに併記する。8行目から A・B に `Bennett Number`、C・E・G に `Bennett Text`、D に `Bennett Date`、F に `Bennett Measurement` を使う。C と G の左インデントで数値列との間隔を取る。調製日は実日付、測定回は初回または調製日をそろえた再試験を原記録の識別子で記し、G からその測定日と元 CSV 行をたどれるようにする。
- `Decision basis` の A7:G7 を `Interval (h)`、`Basis round`、`Sample n`、`Group CV`、`CV criterion`、`Disposition`、`Evidence reference` に替える。両シートの見出しは `Bennett Header`。各判断の根拠を8行目から置き、A に `Bennett Number`、B・F・G に `Bennett Text`、C に `Bennett Total`、D・E に `Bennett Summary Percent` を使う。G に採用した明細範囲を記し、C と D はその範囲だけを集計する。初回と再試験を併記する場合は判断に用いた行を明示する。同じ試料を複数回測定した場合は、総試料数に重複計上しない。
- 明細は30 pt、根拠行と集計行は32 ptを目安にし、折返しに合わせて広げる。集計が必要なときは最終根拠行の直後の A:B を結合し `Bennett Total Label`、件数は `Bennett Total`。注記は次の行の A:G を結合して `Bennett Note`。両シートの印刷範囲を A1:G の最終使用行までに更新し、US Letter 横・固定倍率78%・反復行1〜7を保つ。30明細を群別に10行ずつ置く場合は17・27行目の後に横改ページを入れる。少数明細では改ページを追加しない。
- 判断理由の DOCX と Desktop の面談準備稿には Findings review を使い、初回の所見、調製日をそろえた再試験、判断に採用した測定回を分けて記す。準備稿は初回と再試験の対応を紙面に注記し、`bin/office-pdf` で出した PDF を `bin/scan` に通す。群内のばらつきの PNG は追跡表と同じ採用値を使い、交換間隔、測定回、母数、単位を示す。
- Staff-training の説明には Laboratory director briefing を使い、9月23日の面談で確認した30試料、72時間群の CV 21% と基準15%、次期を48時間までとした理由を示す。合意事項のテキスト PDF は Laboratory operating decision の Decision、Basis、Application の3節で組む。ここで扱うのは培地交換の間隔。上清の保存上限24時間は別の業務記録で扱う。

### Fairmont の培地証明書と保管点検・再教育

2025年2月5日の照合では、Deborah 発行の証明書4通を調製記録の抜粋と比較する。証明書上の調製日、調製記録上の日付、両方の原記録参照を残す。相違の1通を差し戻し、該当分の使用を保留とする。2026年2月5日の巡回では、開封日が空欄の2容器の処置と、対象9人への再教育を記録する。前年の照合と翌年の巡回は別々の記録として扱う。

#### 証明書と照合表

1. Fairmont の直接組版 PDF は `\FairmontCertificate{certificate no.}{issue date}{issued by}` を使う。 `\FairmontSection{heading}` で Material identification、Preparation record、Issue statement を組み、個別のラベルと値には `\FairmontField{label}{value}` を使う。発行日は管理欄、証明書に記載された調製日は Preparation record に置く。Bennett 側の相違の指摘は照合表と差戻しのメールに記す。
2. Laboratory records の `Certificate check` の B4:C4 に Bennett の正式な TBL 番号、E4:G4 に作成者、B5:C5 に現地レビュー日、E5:G5 に供給者を入れる。結合の左上セルを使い、B5 は実日付とする。照合表の A7:G7 はアイリス色の `Bennett Header`。
3. 8行目から証明書1通につき1行を作る。A は `Bennett Number`、B・C は原記録の識別子を文字列で保持し `Bennett Text`、D・E は実日付に `Bennett Date`、F・G は `Bennett Text`。32 pt を行高の目安にし、根拠の折返しが多い行だけ広げる。右寄せした A と B の間は、B の左インデントを維持して離す。
4. 集計を置く場合は、最終明細の直後で A:B を結合し、A・D・F に `Bennett Total Label`、C・E・G に `Bennett Total`。4通の見本では C に `=COUNTA(B8:B11)`、E に `=COUNTIF(F8:F11,"Dates agree")`、G に `=COUNTIF(F8:F11,"Returned / hold")`。原稿で採用した判定語と明細の実範囲に合わせる。集計行は32 pt、次行の注記は A:G を結合して `Bennett Note` を使い28 ptを目安にする。
5. A1:G の実際の最終行までを US Letter 横・80%・反復行1〜7で印刷する。4行は改ページなし。明細を32 ptとした24行の見本は10・19件目の後で改ページする（openpyxl の `Break(id=17)` と `Break(id=26)`）。行高を変えた場合は末尾の明細・集計・注記が同じ頁に収まる位置まで改ページを調整する。照合紙は `bin/office-pdf` で書き出し、原稿で特定した日付に丸を置いてから `bin/scan` に通す。調製記録の CSV には元の記載を保持する。

#### 外箱の照合と返品

- Fairmont の原簿写し・出荷明細・返品関連書類は `\FairmontSupplyRecord{title}{reference}{record date}{issued by}` を使い、宛先をヘッダの直後に置く。既存の `\FairmontField` と `\FairmontSection` を使い、調製日、出荷日、返品受領日をそれぞれ実際の欄名で示す。原簿の写しでは原記録の日付と写しの確認日を分け、台紙を組んでからスキャンする。訂正証明は Medium preparation certificate を使用する。
- 外箱照合 XLSX は Laboratory records の `Certificate check` の書式を引き継ぎ、`Dispatch reference` と `Carton check` の2シートで使う。前者は出荷明細の記載、後者は現物で読めた文字と確認済みの番号を別々に保持する。両シートの社章・管理欄・反復見出しを残し、明細行数に合わせて印刷範囲を設定する。
- 外箱の現品票・在庫移動票・返送引渡し票は Measurement work sheet を使い、実際の業務に応じて管理欄を `Inspection date`、`Posting date`、`Handoff date` とする。確認できた文字と照合によって確定した番号は別欄に記す。外箱の判定書には Quality deviation report を使用する。

#### 巡回票・処置・再教育

- Laboratory safety record の巡回票は `\BennettRecord[Walk date]{title}{document no.}{walk date}{recorded by}` の後、Walk scope、Container observations、Handoff の順で組む。 `BennettWalkTable` の列は番号、場所と識別子、開封日、所見・処置。見つけた空欄は開封日欄にそのまま残し、所見欄に空欄だったことを記す。
- 受講記録では `\BennettRecord[Session date]{title}{document no.}{session date}{recorded by}` の後、Session、Attendance、Filing の順で組む。 `BennettAttendanceTable` に番号、受講者、署名、日付を原稿の人数分入れる。署名前の台紙を組む場合は署名欄に `\rule{1.7in}{.35pt}` を置く。両方の表で、実際の記録行を `\\` で閉じ、手書きの余白が必要な場合は `\hline` で記入欄を区切る。TeX で台紙を組み、巡回時の手書き記入または受講時の署名を載せた紙面を `bin/scan` に通す。
- Quality/Deviations の処置記録は Quality deviation report。Occurrence and records reviewed で巡回票と容器を参照し、Disposition に研究用から外したこと、Analysis and filing に巡回票と記入例の対応を記す。
- Staff-training の草稿は Findings review を開き、4節を What the walk found、Example 1: completed label、Example 2: opening date missing、How to record the referral に替える。Caption に番号・日付・作成者・版の状態を入れる。受領日と開封日の記入例を分け、空欄の例から巡回票の指摘と容器の処置をたどれるようにする。
- 説明用 PPTX は Laboratory director briefing。表紙に番号・日付・作成者、本文に巡回の指摘、2段に記入済みと空欄の場合、表に対象と件数、図にラベルのどの欄を見るかを置く。

### Whitmore 再提出と次期申請予算

#### 予算ブックと相談時のスキャン

1. Grant budget を開き、11月の積算には `Cost detail`、翌8月の配分審査には `Allocation comparison` を使う。別々のブックとして保存し、使わないシートは外す。B4:C4 の左上に正式な TBL 番号、E4:G4 に作成者、B5:C5 に実日付、E5:G5 に申請名を入れる。日付の表示形式は `mmm d, yyyy`。行4・5の折返しと32 ptの高さを保ち、長い申請名は行高を広げる。
2. `Cost detail` は8行目から、A の連番を `Bennett Number`、B・C の費目と積算根拠を `Bennett Text`、D の金額を `Bennett Currency`、E:G の参照・確認状態・注記を `Bennett Text` で追加する。共同測定費 USD 18,000 の行から、Monica との相談と費目説明をたどれるようにする。Joseph が確認する費用の参照を明細ごとに入れる。最終明細の直後で A:B を結合して `Total requested`、D を明細の `SUM` とする。D に `Bennett Currency Total`、ラベル・注記欄に `Bennett Total Label` を使う。合計は USD 56,000。
3. `Allocation comparison` は8行目から、A を `Bennett Number`、B と F:G を `Bennett Text`、C・D を `Bennett Currency`、E を差額 `=D8-C8`（8行目の例）と `Bennett USD Change` にする。C に増設を含む検討案、D に審査に出す配分案を置き、判断済みの版は列見出しを `Approved (USD)` に替える。装置増設は承認額 USD 0、低濃度評価は USD 24,000、申請総額は USD 38,000。具体的な検討額と移動元・移動先は計画と原稿で確定し、根拠の見積や費用明細を F に、判断理由を G に置く。最終明細の直後に A:B を結合して `Total by option`、C:E は各列の明細だけを `SUM`、C・D に `Bennett Currency Total`、E に `Bennett USD Change Total`、ラベル・注記欄に `Bennett Total Label`。同じ金額を内訳と小計に重ねて集計しない。
4. 明細は33 pt、合計は31 ptを目安にし、折返しに合わせて広げる。注記を置くときは次行の A:G を結合し、`Bennett Note` を使い27 ptを目安にする。金額は数値で入力し、USD は記号付きの整数表示とする。差額は正負の符号付き、ゼロは `$0`。数値は右寄せで字下げ1、B と、金額のすぐ右の E（積算）または F（配分比較）は左字下げ1。実際の最終行までを A1:G で印刷し、US Letter 横、固定倍率78%、反復行1〜7、左下 `GRANT BUDGET` と右下のページ番号を引き継ぐ。少数明細は改ページなし。33 pt の23・24行の見本では明細10・19行目の後（`Break(id=17)` と `Break(id=26)`）で改ページし、最終明細・合計・注記を同じページに収める。実際の行数・行高を変えたときは印刷プレビューで境界を調整する。
5. 相談時の書込みを保存する場合は、その時点の予算案を `bin/office-pdf` で出し、原稿で指定した金額や費目に印を入れ、紙面を `bin/scan` に通す。書込みで数字や出典が隠れていないことを確かめる。

#### 改訂原稿、説明、決定と費目説明

- 改訂原稿は Findings review の表題と4節を差し替える。管理行に REV 番号・日付・作成者・版を入れ、`Request summary`、`Joint measurement`、`Other requested costs`、`Resubmission` の各節を埋める。申請総額と共同測定の上限を Cost detail と照合し、提出版は同じ DOCX から `bin/office-pdf` で出す。
- 室長説明は Laboratory director briefing の表紙に BRF 番号・日付・作成者、本文に審査範囲と Joseph の照合先、2段に検討案と推奨案、表に両案の費目別金額、図に配分と単位・出典を入れる。資料が審査後の版なら Robert の判断と配分を明示する。
- Robert の判断は Laboratory operating decision に `Decision`、`Basis`、`Application` の3節で組む。`Approved by` には Robert、`Prepared by` には原稿の作成者を入れる。審査した案と承認した配分を明記し、費用明細を参照する。決定の対象は次期申請予算とする。
- Whitmore 発行の PDF は `\WhitmoreGuidance{title}{guidance ref.}{issue date}{grants officer}` と `\WhitmoreSection{heading}` を使う。`Cost categories`、`Joint measurement`、`Revised package` に費目の説明、共同測定の扱い、改訂書類の指示を記す。管理欄の引数には値だけを渡し、ラベルはクラスに任せる。

### 2024年11月の社内利用と回収

- Lab-share の説明稿は Findings review。表題と管理行に REV 番号・現地日付・作成者・版を入れ、4節を `Materials under review`、`Source-date check`、`Copy handling`、`Hold and filing` に替える。照合した資料、元の測定日、配布の取扱い、回収・保管の担当を記す。会議記録を作る場合は Laboratory review minutes を使う。
- 配布先別回収票は Measurement work sheet を開き、`\BennettRecord[Return date]{title}{document no.}{return date}{recorded by}` に値だけを渡す。 `Distribution locations`、`Copies located and collected`、`Filing and exceptions` を設ける。 `BennettBenchTable` の4列に通し番号、配布先、回収・交換・継続の状態、対象資料と回収先を入れる。未回収分は所在確認の担当と期限を所見または例外欄に記す。
- Deviation の利用先別判断は Quality deviation report の3節を維持する。Disposition に資料ごとの取り下げ・差し替え・継続を並べる。差し替えは残す測定日・範囲と旧版の扱い、継続は測定値のない予定表であることを記す。Analysis and filing では Robert が確認した資料の取扱い、Lauren の回収票、Anthony が管理する44件の継続保留を参照する。11月の追加点検は装置の記録として扱う。
- 赤字スキャンは該当版の配布見本を印刷形式にし、取り下げる図または差し替える範囲に赤字を置いてから `bin/scan` に通す。元の版と指摘箇所が読める状態を確認する。取り下げた PNG は配布前の図を保存し、対応する版と出典日を照合表で引けるようにする。残す範囲の CSV は原稿指定の採用範囲だけを書き出し、行 ID・元の測定日時・単位・原値を維持する。

#### 利用予定と出典日の照合表

1. Laboratory records を別名保存して `Run readings` だけを残し、`Planned uses` に改名する。A2 に表題、B4 に TBL 番号、E4 に作成者、B5 に実日付を入れる。D5 を `Scope` に替え、E5 に装置と利用範囲を入れる。結合・折返し・社章を引き継ぐ。
2. A7:G7 は `Bennett Header` のまま No.、Material / revision、Desk copies、Measured date、Planned use、Handling、Source / copy location に替える。8行目から資料・出典日・利用先をたどれる行を作る。A・C は右インデント1の `Bennett Number`、B・E:G は左インデント1の `Bennett Text`、D は左インデント1の `Bennett Date`。予定表の D は空欄にし、測定値の列がないことと確認元を G に記す。値を伴う資料は、ファイル保存日から転記せず、元の測定日と参照先を記す。差し替え版の行には残す測定日を入れ、G に旧版の出典範囲を記す。旧版を明細にも載せる場合は行と版を分ける。
3. 枚数の記録がある行だけ C を埋める。同じ紙が出典日ごとに複数行へ載る場合はその枚数を重ねて数えず、回収の合計は回収票で確認する。明細の最後の次行で A:G を結合し、`Bennett Note` で保留通知番号と判断の範囲を示す。
4. 明細は43 pt、注記は28 ptを目安にし、折返しに応じて広げる。US Letter 横・固定倍率78%・反復行1〜7を保ち、印刷範囲を A1:G の最終行にする。3行は改ページなし。43 pt の18行は9行目の後（`Break(id=16)`）で改ページする。実際の行数・行高に応じて改ページを調整し、全頁で番号、管理欄の値、A/B と C/D の間隔、折返し、最終明細と注記を確認する。

### 2025年9月の週次受渡し実習

- 役割別教材は Laboratory director briefing を使う。表紙に BRF 番号・日付・作成者を置き、本文では引渡し側、受取側、観察者が残す記録を示す。2段で通常受渡しと受取担当交代を対比し、表で差戻し時の記録と対応を示す。役割交代図 PNG は 12:5（例 840×350 px）で作り、左右に交代前後の担当名、中央に交代時刻を記す位置を示す。`BCE Figure and Caption` の左の画像枠に入れ、別の比率の図は PowerPoint 節の手順で全体を収める。スライドを画像にして、左右の担当名と交代時刻の記入位置がすべて読めることを確認する。
- 観察票は Measurement work sheet の `\BennettRecord[Practice date]{title}{document no.}{practice date}{recorded by}` を使う。本文は `Roles and scenario`、`Observed handoff`、`Follow-up and filing` の3節。観察者が双方の署名、交代前後の担当と交代時刻、差戻しの有無を記録できる余白を確保する。原票と控えで記載が違う場合は記録の所在も残す。観察者の記入を載せた紙面を `bin/scan` に通す。
- 習得状況は Laboratory records の `Run readings` を残し、`Weekly practice` に改名する。A2・B4・E4・B5 に表題・TBL 番号・作成者・現地日付を入れ、D5 を `Scope` に替えて E5 に対象期間と実習範囲を記す。A7:G7 は `Week`、`Scenario`、`Practice date`、`Observer`、`Receiver / change`、`Outcome`、`Record / follow-up`。8行目から観察1件につき1行を追加し、A は `Bennett Number`、C は `Bennett Date`、B・D:G は `Bennett Text`。2週目の控えに残った記載と Lauren が保管した原票への参照を所見に残し、後の2週の交代時刻と引継先をそれぞれの観察票から転記する。行高は43 ptを目安に広げ、最終明細の次行の A:G を結合した `Bennett Note` に単独担当と同席が必要な範囲を記す。印刷範囲は A1:G の最終行まで。US Letter 横・固定倍率78%・反復行1〜7を保つ。
- 差戻しの記入例は Findings review を開き、管理行に REV 番号・日付・作成者・版を入れる。本文は `Scenario`、`Entry as received`、`Return entry`、`Resubmission and filing` の4節にし、差戻し時点の記載と再提出時に記録する内容を分ける。
- 担当範囲の決定 PDF は Laboratory operating decision の `Decision`、`Basis`、`Application` を使う。管理欄の承認者は Melissa。通常時の単独担当、判断に用いた観察票、例外時に同席を続ける範囲をそれぞれの節に記す。

## 印刷確認

上の成形手順に沿って、明細が少ない場合と続頁がある場合を確認する。9月の再試験集計は4件・24件、予算の積算は2件・23件、配分比較は3件・24件、11月の利用照合表は3件・18件が確認用の行数の目安。4件の再試験集計でも、日別集計と原値明細の2シートを出力する。予算の印刷確認に使う明細と金額は組版用。成形には原稿・計画の明細と金額を使う。

`bin/render` で全ページを画像にし、管理番号・日付・作成者・対象が全文表示され、数値から隣の文字列までに余白があることを確認する。続頁では列見出しと管理欄を確認し、最後の明細・集計・注記が同じ頁にあることを確かめる。9月の実施許可、日別作業票と所見、11月の説明稿、回収票、利用先別判断と赤字スキャンでは、管理欄と各節の本文を確認する。作業票と赤字スキャンは、紙面上の元の記録と追記がいずれも読めることを確かめる。

見本と画像は作業ごとの scratch に置く。scratch は受入または破棄に伴って削除されるため、型の一覧と成形手順は見本ファイルを参照せずに使えるようにしている。
