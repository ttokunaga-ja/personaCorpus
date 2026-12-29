# BRT Booking Systems Ltd の文書の型

## BRT の型

| 型の名前 | 組織・作成者と用途 | ファイル名 | 見た目 |
|---|---|---|---|
| Monthly service availability report | BRT Reliability Engineering。Daniel が月次の速報と確定報告を直接組版 | `brt-monthly-availability.cls` | A4 縦、表紙なし。青の題と照合表、橙の罫線。Reliability Engineering • Internal とページ番号 |
| Monthly availability bounds | BRT Reliability Engineering。Daniel が確認済みの停止と観測不能を別に入力し、可用性の上下限を計算 | `brt-availability-bounds.xlsx` | A4 横。青地白字の繰返し見出しと橙の罫線。分数と上下限を右寄せ |
| Incident review | BRT Reliability Engineering。Daniel と Matthew が、事後報告で発生・検知・復旧の時刻、影響の根拠、対策を記録 | `brt-incident-review.docx` | A4 縦、独立表紙なし。社名と段形のマーク、青い題と節見出し、橙の罫線 |
| Reliability meeting record | BRT Reliability Engineering。Daniel が打合せで照合した根拠、決定と担当者を記録 | `brt-reliability-meeting.docx` | A4 縦、独立表紙なし。事後報告と共通の書式で、議題・照合・決定の三節 |
| Night duty handover | BRT Reliability Engineering。引継ぎ担当者が当番枠、未解決の通知、送付先と受領確認を記録。旧票 BRT-NH-20240408-001 は Andrew Cartwright が Daniel の当番について作成 | `brt-night-handover.docx` | A4 縦、表紙なし。共通の青と橙、当番枠・未解決事項・連絡の三節 |
| Change decision | BRT Operations。Anjali が通常変更の凍結・延期・限定再開の判断、根拠、次回確認の条件を記録。承認記録はこの型で編集して PDF にできる | `brt-change-decision.docx` | A4 縦、独立表紙なし。冒頭が判断欄。フッタは Operations • Internal |
| Change queue | BRT Reliability Engineering。Matthew が変更待ちの案ごとに、机上確認の扱い、本番日程、根拠の担当と次に確かめることを記録 | `brt-change-queue.xlsx` | A4 横。段形マーク、橙罫、青地白字の繰返し見出し。案名の手前に右寄せの行番号 |
| Ticket issue reconciliation | BRT Reliability Engineering。Daniel が受付控えと発券控えを照合し、発券状態と引渡し先を分けて記録 | `brt-ticket-issue-reconciliation.xlsx` | A4 横。段形マーク、橙罫、青地白字の繰返し見出し。照合の根拠と引渡し先は折返し |
| Identity access and recipients | BRT Reliability Engineering。Daniel が Passenger Identity 演習の操作権限と、交代前後の承認控えの受領者を照合 | `brt-identity-access-review.xlsx` | A4 横。段形マーク、橙罫、青地白字の繰返し見出し。操作の観察結果と控えの配送結果を別行で表示 |
| Monthly error budget | BRT Reliability Engineering。Daniel が UTC 窓ごとの対象件数・消費量を照合し、月初来の残率を計算 | `brt-error-budget.xlsx` | A4 横。青地白抜きの見出し、橙のブランド罫線、青い上罫線の集計行 |
| Peak capacity comparison | BRT Reliability Engineering。Daniel が混雑時間帯の同一基準需要に対し、旧上限と承認後の上限を比較 | `brt-capacity-comparison.xlsx` | A4 横。エラーバジェットと共通の段形マークと青・橙。需要・上限・符号付き差分を小数 2 桁で横に並べる |
| Reserve capacity payment and usage | BRT Reliability Engineering。Daniel が Palmer の見積と利用日別集計を照合し、Richard に支払月と利用月の見込みを示す | `brt-reserve-period-reconciliation.xlsx` | A4 横。段形マーク、橙罫と青地白字の繰返し見出し。支払月・利用月と、それぞれの GBP 金額を別列に置く |
| Overflow usage check | BRT Reliability Engineering。Daniel が Palmer の利用明細の版ごとに UTC 時刻・請求分数・GBP 金額を Richard と照合 | `brt-overflow-usage-check.xlsx` | A4 横。段形マークと橙罫、青地白字の繰返し見出し。時刻、分、単価、金額、根拠を分ける |
| Desk report classification | BRT Reliability Engineering。Daniel が窓口報告の社内速報と聞取り後の分類を Claire と照合 | `brt-desk-report-classification.xlsx` | A4 横。BRT の段形マーク、橙罫線、青地白字の繰返し見出し。分類別の前後件数、増減、時刻の根拠と取扱いを並べる |
| Weekend demand comparison | BRT Reliability Engineering。Daniel が Palmer の予測と Fare Payments の実測を同じ UTC 枠で照合 | `brt-weekend-demand-comparison.xlsx` | A4 横。青地白字の繰返し見出しと橙罫。開始・終了、予測・実測、符号付きの差、根拠を分ける |
| Closeout evidence | BRT Reliability Engineering。Daniel と Matthew が変更時点の確認と後日の観測を同じ変更番号で照合 | `brt-closeout-evidence.xlsx` | A4 横。Night と Follow-up の両シートに段形マーク・青地白字の繰返し見出し・橙罫線。後日の観測日時と記入日時は別列 |
| Post-incident report deadlines | BRT Reliability Engineering。Daniel が締め日別に初回正式発行を照合し、休日をまたぐ期限を確認 | `brt-report-deadlines.xlsx` | A4 横。段形マーク、橙罫、青地白字の繰返し見出し。Deadlines に英国現地の期限と UTC の照合、UK holidays に適用する休日 |
| On-call duty exchanges | BRT Reliability Engineering。Daniel と Andrew が翌月の交代枠、交代前と確定後の担当者を照合 | `brt-duty-exchange.xlsx` | A4 横。青地白字の見出し、橙のブランド罫線。英国現地の開始・終了、時間帯、交代前後の担当を分ける |
| Duty handover receipt check | BRT Reliability Engineering。Daniel と Carys が未確認事項の送信、受け手の返答、次回確認を当番控えと照合 | `brt-handover-receipt-check.xlsx` | A4 横。BRT の段形マークと橙罫、青地白字の繰返し見出し。UTC の時刻を3列に分け、照合根拠と確認の担当を右端に置く |
| Weekend duty leave overlap | BRT Reliability Engineering。Daniel と Andrew が夏季週末の予定の一次担当、相互代行候補、承諾済みの当番を照合 | `brt-weekend-leave-overlap.xlsx` | A4 横。青地白字の繰返し見出しと橙罫。代行可否と承諾・条件を別欄に置く |
| Weekend duty and handover | BRT Reliability Engineering。Daniel が確定した当番枠、連絡順と交代時の読合せを部内配布 | `brt-weekend-duty-sheet.cls` | A4 縦、表紙なし。青地白字の繰返し見出し、橙罫、部門名と頁番号。開始と終了はそれぞれ日付・現地時刻・時間帯を表示 |
| Ticket archive recovery guidance | BRT Customer Support。Claire が点検で確認した復旧点と、運行側がどの時点までの乗車券記録を確認できるかを説明する修正案。確定稿は同じ Word 文書から PDF に書き出せる | `brt-ticket-recovery-guidance.docx` | A4 縦、表紙なし。青い見出しと橙の罫線。各ページのフッタに Customer Support とページ番号 |
| Westbury desk briefing draft | BRT Customer Support。Claire が帰宅時間帯の窓口説明、次に報告してほしい時間帯と回答期限を Stephen と読み合わせる草稿 | `brt-westbury-desk-brief.docx` | A4 縦、表紙なし。BRT の段形マーク、青の題と節見出し、橙の罫線。各ページのフッタに Customer Support とページ番号 |
| Ticket office switch contact card | BRT Customer Support。Claire が Fairfield と読み合わせた切替文面、連絡順、受領確認を窓口配布用に確定するときに使用 | `brt-ticket-office-contact-card.docx` | A4 縦、独立表紙なし。青い見出しと橙罫。Customer Support とページ番号をフッタに表示 |
| Desk handover exercise role card | BRT Customer Support。Claire が Fairfield の昼番・遅番・発信役・観察役に、受領済み連絡の引渡しを試すための指示を渡す | `brt-desk-handover-role-card.docx` | A4 縦、表紙なし。BRT の段形マーク、青い題と節見出し、橙罫、Customer Support とページ番号 |
| Ticket archive interval comparison | BRT Reliability Engineering。Daniel と Sanjay が試験用の保管間隔ごとに UTC の観測枠、開始数、前回の書込みとの重複、追跡結果を照合 | `brt-archive-interval-comparison.xlsx` | A4 横。青地白字の繰返し見出し、橙の罫線。分・件数は右寄せ、直後の観測枠と根拠欄は左インデント付き |
| Ticket archive recovery point comparison | BRT Reliability Engineering。Daniel と Sanjay が基準時刻、復旧点、時点の差と目標を照合 | `brt-recovery-point-comparison.xlsx` | A4 横。青地白字の繰返し見出し、橙の罫線、二つの UTC 日時列と右寄せの分・目標列 |
| Refund and booking reconciliation | BRT Reliability Engineering。Daniel が返金予定日別に返金の提出状況と予約の突合結果を照合する内部用集計。予約明細は載せない | `brt-refund-reconciliation.xlsx` | A4 横。共通の段形マークと青・橙、青地白字の繰返し見出し、右寄せの件数 |
| Boundary sensitivity | BRT Reliability Engineering。Daniel が時間帯別の決済結果と、割当て先を変えた場合の比較を運用部へ共有する | `brt-boundary-sensitivity.xlsx` | A4 横。BRT の段形マーク・青地白字の繰返し見出し。割当てと時間枠、件数、率、根拠を別欄に置く |
| Shadow read dispositions | BRT Reliability Engineering。Daniel が単一の読取り観察枠の結果を、照合対象・抽出・初回表示差・時刻合わせ後の判定に分けて運用部へ共有する | `brt-shadow-read-dispositions.xlsx` | A4 横。段形マーク、橙罫と青地白字の繰返し見出し。件数と判定・根拠を別列に置く |
| Travel claim reconciliation | Daniel が Finance の Richard に申請行単位の証憑・取下げと訂正前後の金額を示す | `brt-travel-reconciliation.xlsx` | A4 横。BRT 共通の社名・青い繰返し見出し・橙の罫。GBP は右寄せ、小数 2 桁 |
| Reliability briefing | BRT Reliability Engineering。Daniel が運用上の判断と根拠を共有し、Emma と Passenger Identity の初回・再演習の結果を比較する。引継ぎ研修や乗車券保管間隔の試験候補選定にも使う | `brt-reliability-briefing.pptx` | 16:9 白地。全レイアウト共通で上部に社名と段形のマーク、上下に橙の細い罫線 |
| Customer service update | BRT Customer Support。Claire が Westbury などへ復旧と引き続き適用する制約を説明する直接組版 PDF | `brt-customer-update.cls` | A4 縦、独立表紙なし。青の題と小見出し。各ページ下部に Customer Support とページ番号 |
| Handover retraining record | BRT Reliability Engineering。Daniel が模擬引継ぎで確認した誤り、再受講の確認、当番入りの判断を記録する直接組版 PDF | `brt-handover-retraining.cls` | A4 縦、表紙なし。青の題と段階別の確認表、橙の罫線、各ページ下部に Reliability Engineering とページ番号 |
| Service recovery exercise report | BRT Reliability Engineering。Daniel が Emma と確認した Passenger Identity の復旧演習について、計測範囲・承認待ち・判断を記録する直接組版 PDF | `brt-recovery-exercise.cls` | A4 縦、表紙なし。青い題と区間・所要分・観察事項の表、橙の罫線。段形の社名マークと Reliability Engineering • Internal、ページ番号 |
| Travel expense close | BRT Finance。Richard が申請者に月末の承認額と支給状況を通知する直接組版 PDF | `brt-travel-close.cls` | A4 縦。共通の青と橙、金額は右寄せ。Finance • Internal のフッタ |

## 社外の型

| 型の名前 | 組織・作成者と用途 | ファイル名 | 見た目 |
|---|---|---|---|
| Service observation | Westbury Coach Cooperative。Stephen が発券・配車窓口の観察事項を BRT に正式な文書で返す場合 | `westbury-service-observation.docx` | A4 縦、独立表紙なし。中央に円と橋のマーク、緑の明朝体の社名・見出し、鈍い金色の罫線 |
| Crew cutoff notice | Westbury Coach Cooperative Operations Desk。Stephen が乗務締切の時間基準と締切前後の窓口の扱いを通知する直接組版 PDF | `westbury-crew-cutoff.cls` | A4 縦、表紙なし。円と橋のマーク、緑の社名と題を中央に配置し、金色の罫線を引く。フッタに Operations Desk とページ番号 |
| Demand forecast and capacity assessment | Palmer Capacity Services。Louise が予測値、共通基準、繁忙帯、見積もりの前提を報告する直接組版 PDF | `palmer-capacity-forecast.cls` | A4 縦、独立表紙なし。右上に重ねた菱形と社名。紫のセリフ体の表題、薄紫の管理欄、ページ下部に部門名と頁 |
| Capacity usage statement | Palmer Capacity Services。Louise が利用区間、課金分数、単価と利用料を BRT に示す直接組版 PDF | `palmer-usage-statement.cls` | A4 縦。Palmer 共通の社名・菱形・紫の題。版を管理欄の下に置き、濃紫の列見出しを続頁にも表示する。合計は薄紫 |
| Storage recovery witness observations | RJS Data Storage Ltd、Patrick。BRT の乗車券保管復旧点検に立ち会い、時計の読み合わせ、復旧点の照合、または間隔の比較観測と追跡事項を記す直接組版 PDF | `rjs-storage-witness.cls` | A4 縦、表紙なし。左上に積層マークと社名、右上に Storage Assurance、青緑の短い太罫と薄緑灰の管理欄。頁番号は下中央 |
| Staffed desk switch receipt record | Fairfield Ticket Services Ltd。Hannah が演習時に各有人窓口が受け取った時刻と例外を記録し、BRT に返す直接組版 PDF | `fairfield-desk-receipt.cls` | A4 縦、表紙なし。左上に社名、右上に切取線つきの切符マーク。臙脂の題と薄い桜灰の管理欄・繰返し表見出し |
| Staffed desk shift extract | Fairfield Ticket Services Ltd。Hannah が確認対象の窓口と昼番・遅番の交代枠を抜粋する直接組版 PDF | `fairfield-desk-receipt.cls` の `\FairfieldShiftExtract` | 受付記録と同じ Fairfield の A4 縦書式。管理欄に対象期間、明細に現地の交代時刻と交代前後の担当 |
| Guest folio and merchant card receipt | Henmere House Accounts が宿泊明細を発行し、Henmere House が別発行のカード支払控えを渡す | `henmere-house-folio.cls` | 明細は緑のセリフ体の屋号と初頁の発行元を持つ A4 縦。続頁に明細番号と列見出しを再掲し、下中央に頁番号。控えは 88 × 124 mm の黒字等幅レイアウト |

Westbury、RJS、Fairfield の型は各社が発行する文書に用いる。Claire が Westbury に送る PDF には BRT の型を用いる。配布物の形式と必要性はファイル計画に従う。Desktop の調査図やメモ、監視集計 CSV、メールには、それぞれの自然な形式を使う。当番の聞取り MD、判断に迷った事例の TXT、交代確認 EML、連絡順の板書写真 JPG も、各形式のまま残す。

2024 年 11 月の Westbury の予約準備確認では、Stephen 発の乗務締切案内は `westbury-crew-cutoff.cls`、Claire の窓口説明案は `brt-westbury-desk-brief.docx`、Customer-updates の回答 PDF は `brt-customer-update.cls` を使う。質問案は MD、匿名の時間帯集計は CSV、日別の分布は PNG、Support 案内の保存は HTML の形式を保つ。集計表と図では、便の乗務締切までの残り時間で区切り、営業日 10 日すべてで準備が間に合ったことと、締切前 5 分に確認遅延が集中した 2 日を別々に示す。

2025 年 6 月の Fare Payments 週末照合では、Louise の予測 PDF に `palmer-capacity-forecast.cls`、Daniel の比較表に `brt-weekend-demand-comparison.xlsx`、準備時刻の合意 PDF に `brt-reliability-meeting.docx` を使う。実測 CSV、時系列 PNG、Reading-notes の MD、当番向け HTML はそれぞれの原稿から成形する。CSV・表・図の時間軸と集計条件を照合する。当番向け HTML では準備を始める時刻と準備が完了した時刻を区別し、現地時刻には BST を明記する。

2025 年 12 月の年末容量費用の照合では、Louise の見積 PDF に `palmer-capacity-forecast.cls`、Daniel の支払月・利用月照合に `brt-reserve-period-reconciliation.xlsx`、予算説明に `brt-reliability-briefing.pptx` を使う。共有用の決定控えは `brt-reliability-meeting.docx` から PDF に書き出す。利用日別 CSV、費用推移 PNG、Richard の確認 EML は各原稿の形式を使い、表と図の金額は系列ごとの月の定義と照合する。

2026 年 6 月の SVC-17 再審査では、Change-decisions の 4 案の待ち行列に `brt-change-queue.xlsx`、比較説明に `brt-reliability-briefing.pptx`、Anjali の判断書 PDF に `brt-change-decision.docx` を使う。判断書の Decision に机上確認の対象と本番日程の保留、Basis and restrictions に 6 月月初来の許容 40 件と消費 6 件、Review conditions に次の判断に必要な根拠を入れ、`bin/office-pdf` で書き出す。集計 CSV と PNG は同じ集計期間と分母を明記し、監視対象の試行数と消費率の分母である許容件数を区別する。机上確認の観察は MD、Claire の回答は Customer-updates の HTML とする。回答では確認中の範囲を伝え、顧客への日付の約束は避ける。

## 共通の書式

- BRT は、高さの異なる青い矩形三つと最後の橙の短線に、社名 `BRT Booking Systems Ltd` を添える。交通事業者向けの予約基盤を運用する 135 人の会社の社内書式として、白地に青 `#233E8B`、橙 `#DB703A`、本文の濃い青灰 `#242D3B` を使う。Office の和文・欧文は Noto Sans CJK JP。TeX は和文 Noto Sans CJK JP、欧文 Liberation Sans。PDF の英数字は ASCII のまま検索・コピーできる。織庭の藍と織り目や、オルタの青緑の巡回矢印とはマークと罫線で区別する。
- Palmer は塗りと輪郭の菱形を重ねたマークを右上に置く。紫 `#532C55`、薄紫 `#E9DFEB`、本文の墨紫 `#302A34`。本文・見出しは Liberation Serif と Noto Serif CJK JP。社名・管理欄・表の見出し・フッタは Liberation Sans と Noto Sans CJK JP。
- Westbury は円枠の中に橋のアーチと橋桁を描き、社名を中央に置く。緑 `#3B5239`、鈍い金色 `#987440`、本文の濃い灰緑 `#34382F`。Word の和文・欧文は Noto Serif CJK JP。TeX は和文 Noto Serif CJK JP、欧文 Liberation Serif。
- RJS は保管層を表す三段の青緑の図形マークを社名の左に置く。青緑 `#12665E`、管理欄と表見出しの薄緑灰 `#E5EFED`、本文の濃い灰緑 `#253331`。欧文は Liberation Sans、和文は Noto Sans CJK JP。
- Fairfield は切取線と左右の切欠きのある切符マークを右上に置く。主色は臙脂 `#762E39`、管理欄と表見出しは薄い桜灰 `#F4EAE5`、本文は墨茶 `#362E2C`。欧文は Liberation Sans、和文は Noto Sans CJK JP。
- Henmere House の宿泊明細は Liberation Serif の屋号と罫線に深緑 `#294D3F`、列見出しと残額の背景に淡緑 `#EAF1ED`、本文に Liberation Sans の黒を使う。発行元は Henmere House Accounts。カード領収書は黒の Liberation Mono。独立した発行番号を使い、明細は `HH-48217` のように `HH-` と数字 5 桁、カード領収書は `HHR-8516` のように `HHR-` と数字 4 桁で、相互参照を記す。
- BRT の番号は `BRT-種別-YYYYMMDD-連番3桁`。種別は `IR`（事後報告）、`MT`（打合せ）、`CD`（変更判断）、`EB`（エラーバジェット）、`CP`（容量比較）、`RB`（説明資料）、`CU`（顧客説明）、`NH`（夜間引継ぎ）、`OX`（当番交代）、`TR`（再受講記録）、`EX`（復旧演習報告）、`RP`（復旧点比較）、`TC`（窓口の切替連絡票）。Westbury は `WCC-SO-YYYYMMDD-連番3桁`、Palmer の予測・再確認は `PCS-DF-YYYYMMDD-連番3桁`、RJS の立会い所見は `RJS-WS-YYYYMMDD-連番3桁`、Fairfield の受付記録は `FTS-DR-YYYYMMDD-連番3桁`。いずれも日付部分は文書の発行日、連番は組織・種別・発行日ごとに `001` から取る。業務上の障害番号 `INC-260713` を本文で引用する場合は、文書の管理番号と別に記す。
- 管理欄は完全な番号、発行日（例 `14 Jul 2026`）、作成者のフルネームを入れる。障害の時刻は UTC で表記する。勤務表の日時は Europe/London の現地時刻で、BST または GMT を明記する。初報と確定した内容を両方記す場合は、対象範囲と確認時点を添える。
- 可用性の月報は `AV`、上下限の計算表は `AB`。速報と確定報告は各発行日の番号を使い、確定報告の改訂経緯で速報を引用する。
- 休日当番の休暇照合表は `OL`、確定した配布表は `OW`。いずれも BRT 共通の番号書式を使う。
- 乗車券保管間隔の比較表は `IC`。候補選定の説明資料は `RB`、RJS の間隔観測の所見は同社の `WS` を使う。
- 返金照合表の種別は `RF`。日付と連番の扱いは他の BRT 文書と共通。
- Westbury の乗務締切案内は `WCC-CN-YYYYMMDD-連番3桁`。BRT の窓口説明案と回答は `CU` を使い、同日発行の別文書には別の連番を取る。窓口や乗務の時刻は英国現地時刻で記し、この 11 月の範囲では GMT。技術集計の時刻は UTC と明記する。
- Fairfield の勤務交代抜粋は `FTS-SE-YYYYMMDD-連番3桁`、BRT の役割カードは `BRT-RC-YYYYMMDD-連番3桁`。勤務前の説明は `RB`、Fairfield の受領票は `DR` を使う。3 月の勤務時刻は英国現地の GMT。受領票の欄に記録する時刻は UTC と表示する。
- Office のファイル内部の作成者と日時は、配布物の成形後に進行役が `bin/stamp` で原稿の作成者と計画の日時にそろえる。Excel は保存時に更新日時が書き換わるため、この処理は保存と再計算の後に行う。

- 出張経費では `EC` が原申請・訂正共通の参照番号、`ER` が照合表、`ES` が月末精算控え。発行日の日付と連番は共通書式に従う。評価面談の合意記録には打合せ記録の `MT` を使い、配布 PDF にも同じ番号を残す。
- 年末の予約費用では見積に Palmer の `PCS-DF`、照合表に BRT の `PR`、予算説明に `RB`、決定控えに `MT` を使う。利用月の年を省略せず、見積の利用期間には両端の日付を入れる。

## Word

1. 型を開き、表題の直後に `Record metadata` で二つの段落を足す。1 段目に `Reference  BRT-IR-20260714-001     |     Issued  14 Jul 2026`、2 段目に `Prepared by  Daniel Jennings` の形式で実値を入れる。各組織の番号規則を使う。
2. 既存の見出しの下に原稿を入れ、使わない節は削る。本文は Normal 10.5 pt、段落後 6 pt、行間 1.20。Title 25 pt、Heading 1 は 13 pt、Heading 2 は 11 pt。ヘッダと部門名・ページ番号のフッタは各ページに出る。
   夜間引継ぎは、当番枠とカバー、未解決の通知と最後の確認、連絡先と受領確認を順に入れる。旧版では当時の記載を残す。
3. 表を使うときだけ、実データの行数で `Record table` を挿入する。幅は本文領域の 164 mm 以内。事後報告の照合表は 12 / 31 / 114 mm を目安とする。先頭行を複数ページで繰り返す設定にし、セルを組織の主色で塗って各段落に `Record table heading`（白字・9 pt）を適用する。明細段落は `Record table body`（9 pt）。各行をページ内で分割しない。文字と数値が隣接する場合は数値を右寄せ、数値の直後の文字段落を左寄せ・左インデント 3 mm にする。番号列の次も同様。
4. 行を追加したあとに折返しと改ページを確認する。表の末尾に集計が必要なときは実際の集計行を作り、`Record table body` に太字と主色の上罫線を加える。限定再開の判断は `brt-change-decision.docx` の各節に、承認する変更の範囲、実測余裕とその根拠、再確認の条件を入れる。PDF の場合は `bin/office-pdf 入力.docx 出力.pdf` で書き出す。

5. 乗車券保管復旧の顧客説明は `brt-ticket-recovery-guidance.docx` を開き、管理欄に `CU` の番号と発行日、作成者を入れる。3 節に確認した復旧点、説明できる記録の範囲、照会の扱いを入れる。確定稿から配布用 PDF を出力する場合は `bin/office-pdf` を使う。検証で参照した時刻と点の差は復旧点の古さとして扱い、復旧に要した作業時間と区別する。

6. 確定した窓口連絡票は `brt-ticket-office-contact-card.docx` を開き、管理欄に `TC` の番号・発行日・作成者を入れる。Switch message に窓口へ伝える文面、Contact order に連絡役と合意済みの順番、Receipt and escalation に受領記録の担当と未着時の扱いを入れる。窓口で読む票として、短い文と番号付きの順序を使う。手書き修正の記録をスキャン PDF にする場合も、修正前の連絡票には BRT 共通の書式を使う。

7. Westbury の窓口説明案では `brt-westbury-desk-brief.docx` に `CU` の番号・発行日・作成者を入れる。What the desk can say に確認結果と現行の準備開始時刻、When to report a wait に報告対象の時間帯と窓口で確認する内容、Reply and follow-up に Claire と Stephen の確認事項、回答期限と連絡先を入れる。草稿時点で未合意の話は相談事項として書く。

8. Faregate の切戻し演習の完了条件 PDF は `brt-change-decision.docx` から書き出し、管理欄に `CD` の番号と発行日、発行者を入れる。Decision に完了の判断、Basis and restrictions に初回観察で抜けた 3 分と再演習で決済監視担当を先に配置したこと、Review conditions に旧経路に戻した時刻と決済成功を確認した時刻の両方を UTC で示す条件を入れる。証跡の担当者と Anjali の確認結果は原稿に従う。

9. Fairfield の机上確認の役割カードは `brt-desk-handover-role-card.docx` を開き、`Record metadata` で完全な `RC` 番号、発行日、作成者を入れる。Starting position に演習開始時点で誰が連絡を持ち、何が既に届いているか、Role instructions に発信役・昼番・遅番・観察役が行うこと、Close and debrief に終了条件と聞き取る項目を入れる。配布時点で分かっている内容は原稿に従う。表を使う場合は共通の Word 手順で明細を組む。

10. Fare Payments の準備時刻の合意は `brt-reliability-meeting.docx` を開き、管理欄には `MT` 番号、発行日、記録者を入れる。Agenda に照合の対象と参加者、Evidence reviewed に最大値の差と土曜のピーク時刻の差、Decisions and owners に Matthew の台数据置きの判断と週末の準備開始の変更、次回確認の担当と条件を書く。翌週の実測結果はその時点の確認記録に置く。配布 PDF は `bin/office-pdf` で書き出し、`bin/render` で確認する。

11. 年末容量費用の決定控えも `brt-reliability-meeting.docx` を使う。Agenda に支払月と利用月の照合の目的、Evidence reviewed に Palmer の見積番号と利用日別集計の対象、Decisions and owners に Richard が確認した支払見込みと利用見込み、年末当番向けの容量の扱いを入れる。発行済みの控えは `bin/office-pdf` で書き出す。

12. 事後報告の中間面談は `brt-reliability-meeting.docx` を使う。管理欄に `MT` 番号、発行日、Anjali Shah を入れる。Agenda に面談日時と参加者、Evidence reviewed に対象の締め日と期限内件数および例外、Decisions and owners に休暇前の引受け確認と次の判定時期を記す。面談控えは `bin/office-pdf` で書き出す。

13. 当番引継ぎの受領点検の訂正控えは `brt-change-decision.docx` を使い、完全な `CD` 番号、発行日、判断者を管理欄に入れる。Decision に訂正した件数と点検時刻、Basis and restrictions に当番控えの記載と受け手の返答を照合した結果、Review conditions に未確認事項の担当と次回確認の条件を記す。当日の聞取りは別記録を参照する。発行控えは `bin/office-pdf` で書き出し、`bin/render` で確認する。

## Excel

### Change queue

1. `brt-change-queue.xlsx` の `Change queue` シートを開く。B3:C3 の左上に完全な管理番号（待ち行列の種別は `CQ`。例 `BRT-CQ-20260602-001`）、E3:F3 の左上に作成者、B4:C4 の左上に Excel の日付値、E4:F4 の左上に対象サービス・審査番号・確認時点（UTC）を入れる。4 つの入力先には Noto Sans CJK JP 10 pt、青灰、折返しを設定済み。日時を含む対象範囲が収まるよう 4 行目の高さを調整する。
2. 6 行目が列見出し。7 行目から 1 案につき 1 行を作り、A に行番号を整数で入れて `BRT Count`、B:F に順に案名、机上確認の扱い、本番日程の扱い、根拠の担当者、次の確認内容を入れて `BRT Text` を適用する。A は右寄せ、B:F は左寄せで、どちらもインデント 1 を保つ。明細行は 40 pt を目安に折返しに合わせる。SVC-17 の再審査後の記録では Receipt resend link のみ机上確認を認め、本番日程は 4 案とも保留と記す。
3. 原稿に集計がある場合は最終明細の直後に追加する。A:B を結合して A に集計名、C に `=COUNT(A7:A<最終明細行>)` で案数、D:F を結合して D に集計に対応する判断を入れる。A と D は `BRT Total Text`、C は `BRT Total Count`、結合後に B・E・F の上罫線も A とそろえる。原稿の注記は次行で A:F を結合して `BRT Note` を適用し、行高を調整する。
4. 印刷範囲は A1 から F 列の最終使用行まで。A4 横、横 1 ページ・縦自動、1〜6 行を各ページに繰り返す。最終明細と集計・注記が離れる場合は、2 行で収まる明細の行高を 34 pt に詰めるか、改ページ位置を調整する。集計式は `bin/recalc` で再計算し、`bin/render` で番号全文、先頭の数値と案名の間隔、続頁の見出しとフッタ、最終行の折返しを確認する。

### Ticket issue reconciliation

- `Reconciliation` の B3 に台帳の管理番号 `BRT-TI-YYYYMMDD-連番3桁`、E3 に作成者、B4 に発行日の Excel 日付値、E4 に演習名と照合時点（UTC）を入れる。管理欄は結合セルの左上に入力する。
- 7 行目から受付単位で A:F に受付参照、窓口、受付の根拠、発券の根拠、発券状態、引渡し先を入れ、`BRT Text` を適用する。状態は `Issued`、`Unstarted`、`Unverified`。発券控えに該当がないときも、未着手を確認した根拠と未確認の理由を区別する。
- 最終明細の後に、3 状態をそれぞれ E 列の実明細範囲に対する `COUNTIF` で数え、総件数は A 列の `COUNTA` で確認する。集計は A:B を結合して `BRT Total Text`、C に `BRT Total Count`、注記は A:F を結合して `BRT Note` を使う。旧経路の重複候補と未確認の受付は別に示す。行高は折返しに合わせ、印刷範囲は A1:F の最終使用行までとする。A4 横、横 1 頁・縦自動で 1〜6 行を繰り返し、再計算後に全頁を確かめる。

### Post-incident report deadlines

1. Deadlines と UK holidays の B3 に完全な `BRT-PD-YYYYMMDD-連番3桁`、E3 に作成者、B4 に発行日を Excel の日付値で入れる。E4 はそれぞれ締め日の対象期間、適用する休日暦の範囲。両シートとも管理欄は結合セルの左上に入力する。
2. UK holidays の7行目から、対象の期限計算に必要な休日だけを A 列に Excel の日付値と `BRT Date` で入れる。B:F を行ごとに結合し、B に休日名か根拠を `BRT Text` で入れる。土日は営業日の計算が除く。休日の範囲は締め日の範囲を越えて期限が到来する日まで確認する。
3. Deadlines の7行目から、A に匿名キー、B に Europe/London の締め日、D に期限当日の現地時刻と UTC の差（BST は 1、GMT は 0）、F に初回の正式発行日時を UTC の Excel 日時値で入れる。A・G は `BRT Text`、B は `BRT Date`、C は `BRT Local Time`、E・F は `BRT UTC Time`、D・H は `BRT Count`。C の見出しは型が UK local と表示する。D は数値、隣の E には日時の左インデントを維持する。発行した日時が未確認なら F は空欄にする。
4. 7行目の C は `=WORKDAY(B7,1,'UK holidays'!$A$7:$A$7)+TIME(17,0,0)`。休日参照の末尾を最終休日行に合わせて固定し、休日がゼロなら第3引数を省く。E は `=INT(C7)+TIME(HOUR(C7)-D7,0,0)`。G は `=IF(F7="","Pending",IF(F7<=E7,"On time","Late"))`、H は `=IF(F7="","",MAX(0,ROUND((F7-E7)*1440,0)))` で超過分を表示する。C・E・G・H は実明細の各行に合わせる。判定は時刻の比較で行い、表示用に丸めた分数を使わない。
5. 最終明細の直下に A:E を結合した集計見出しを作る。F に A 列の対象件数、G に G 列の `On time` 件数、H に期限内率を入れる。項目と分母は集計見出しに明記し、F・G は `BRT Total Count`、H は `BRT Total Rate`、見出しは `BRT Total Text`。表の下に注記があれば A:H を結合して `BRT Note` を使う。印刷範囲は両シートとも A1 から実データ・集計・注記の最終行まで広げる。横1頁、縦は自動。1〜6行目を印刷タイトルに残す。短い表と改ページする表を `bin/recalc`、`bin/render` に通し、期限、結果、管理欄、全頁の見出しを確認する。

### Closeout evidence

1. 原型のブックプロパティのタイトルは `Closeout evidence`。`Night` と `Follow-up` の B3 に同じ完全な `CD` 番号、E3 に作成者、B4 に Excel の日付値で発行日、E4 に点検の対象範囲を入力する。管理欄は B3:C3、E3:F3、B4:C4、E4:F4 の結合セルで、値は左上に入れる。原稿の明細を 7 行目から入れる。A、B（Night のみ）、D:F は `BRT Text` とし、UTC 日時列には Excel の日時値と `BRT UTC Time` を使う。空欄であるべき時刻は空セルのまま残す。
2. Night は変更番号・確認項目・観測日時・確認者・結果・原記録を並べる。当夜に裏付けのない行は Pending とし、原稿の式で裏付けのある項目数と全項目が揃う変更数を別に集計する。Follow-up は変更番号・観測日時・記入日時・確認者・結果・記録を並べ、後日の明細は Night の集計に含めない。
3. 行高は折返しと日時の表示に合わせる。集計を置く場合は `BRT Total Text` と `BRT Total Count` を使い、右寄せの集計値と続く左寄せの文字欄でインデント 1 を保つ。原稿の注記は A:F を結合して `BRT Note` を使う。両シートとも A4 横、横 1 ページ・縦自動で 1〜6 行を繰り返し、A1 から F 列の最終使用行までを印刷範囲に設定する。集計と注記が最後の明細から離れたら行高か改ページ位置を調整する。`bin/recalc` 後に `bin/render` で両シートの全頁を確認する。

### Monthly availability bounds

1. `Bounds` シートの管理欄は Monthly error budget と同じセルを使う。発行日と集計対象の UTC 窓は別に記す。
2. 7 行目から A に重複しない UTC 窓、B〜D に対象・停止確認済み・観測不能の分数を入れる。A は `BRT Text`、B〜D は `BRT Count`。E・F は `BRT Rate` を適用すると `0.00000%`（百分率の小数点以下5桁）で表示される。E は `=IF(B7=0,"",1-(C7+D7)/B7)`、F は `=IF(B7=0,"",1-C7/B7)` を例とし、行に合わせる。UTC 窓の折返しに合わせて明細の行高を決める。
3. 最終明細の直後に合計行を足し、B〜D は各列の SUM、E・F は明細と同じ式を合計行の分数に適用する。A は `BRT Total Text`、B〜D は `BRT Total Count`、E・F は `BRT Total Rate`。合計の上下限も `0.00000%` で表示される。目標との比較は丸め前の値で行う。原稿の注記はその下で A:F を結合し、左上に `BRT Note` を適用して折返しに合わせて行高を決める。
4. 印刷範囲は A1 から F 列の最終使用行まで。A4 横、横 1 ページ・縦自動、1〜6 行を繰り返す。式は `bin/recalc`、印刷は `bin/render` で確認する。

### Monthly error budget

1. `Budget` シートを開く。B3:C3 に完全な番号、E3:F3 に作成者、B4:C4 に Excel の日付、E4:F4 にサービス名と集計範囲を入れる。openpyxl では結合セルの左上（B3、E3、B4、E4）に値を入れる。管理欄は折返し付きで、行高は 26 pt。範囲の文が長ければ 4 行目の行高を増やす。
2. 6 行目が列見出し。7 行目以降に原稿の明細だけを追加する。A、C、D は `BRT Count`（桁区切り整数、右寄せ）、B、F は `BRT Text`（折返し、左寄せ）、E は `BRT Rate`（小数 1 桁の百分率、右寄せ）。数値と文字の間隔は、右寄せと左寄せの双方に設定したインデント 1 で確保する。行高は 25 pt を目安に、長い根拠は行高を増やす。
3. 原稿の対象・分母・集計の締切時刻を守って式を入れる。対象件数ベースで 99.9% 目標の見本では E7 を `=IF(SUM(C$7:C7)=0,"",1-SUM(D$7:D7)/(SUM(C$7:C7)*0.001))` とする。行ごとの率を平均せず、重複しない UTC 窓の対象件数と消費量を積み上げる。対象が 0 の場合は空欄、超過は負の残率として表示する。
4. 最後の明細の直後に集計を追加する。A:B を結合して A に集計名、C と D に各列の SUM、E に最終明細行の残率（対象が 0 の場合は空欄）、F に必要な判断や確認先を入れる。文字、整数、率にはそれぞれ `BRT Total Text`、`BRT Total Count`、`BRT Total Rate` を使う。見本と同じ全幅の上罫線にする場合は、結合後に B の上罫線も A とそろえる。注記があれば次の行で A:F を結合し、左上に `BRT Note` を適用。折返しに合わせて行高を決める。
5. 印刷範囲は `A1:F<最後に使った行>`。A4 横、横 1 ページ・縦自動、1〜6 行目を各ページに繰り返す。集計が次ページに単独で出る場合は行高か改ページ位置を調整する。数式の結果を保存する工程では `bin/recalc` を使い、`bin/render` で全ページを確認する。

### Peak capacity comparison

1. `Capacity` シートを開き、管理欄は Budget と同じセルに入力する。E4 にはサービス名と比較に使う基準を入れる。横 1 ページ・縦自動の A4 横、1〜6 行の繰返しと、最終使用行までの印刷範囲も Budget と同じ。
2. 7 行目から、A に行番号 (`BRT Count`)、B に比較案または時間帯 (`BRT Text`)、C に予測需要、D に設備の上限を入れる。C:D は `BRT Multiple`。E の差分は `=D7-C7` と `BRT Signed Multiple` を使い、正値 `+0.50`、負値 `-0.30`、零 `0.00` のように表示する。負の差分は不足を示す。F は根拠または判断 (`BRT Text`)。数値側と文字側のインデント 1 を保つ。明細の行高は 25 pt を目安に折返しに合わせて調整する。
3. 同じ基準の差分を要約する場合は最後の明細の直後に集計行を作る。A:B を結合して A に `BRT Total Text` を指定し、B:D に A と同じ上罫線を設定する。E は `BRT Total Signed Multiple` で `=MIN(E7:E<最終明細行>)`、F は `BRT Total Text` で集計の意味を書く。倍率の単純合計は行わない。次行の A:F を結合し、左上に `BRT Note` で差分の定義や基準の補足を入れる。集計と注記の行高は 25 pt を目安にする。集計がページから離れたら、行高または改ページ位置を調整する。
4. 翌年の実測余裕は観測条件を添えて割合で記録する。比較表の差分（基準に対する倍率）とは単位が異なるため、この差分列には入れない。

### Weekend demand comparison

1. `Weekend demand` シートの B3 に完全な `CP` 番号、E3 に作成者、B4 に Excel の日付、E4 に対象と率の単位・集計条件を入れる。B3:C3、E3:F3、B4:C4、E4:F4 は結合済み。管理欄は折返し付きで、E4 が複数行なら 4 行目を広げる。
2. 7 行目から重複しない UTC 枠ごとに 1 行追加する。A・B は開始と終了の Excel 日時（`BRT UTC Time`）、C・D は同じ単位にそろえた予測と実測（件数または整数の件数率なら `BRT Count`。小数の精度が必要なら原稿に合わせて表示桁を指定）、E は `BRT Variance` の符号付き百分率、F は根拠・不足データの説明（`BRT Text`）。E7 の例は `=IF(AND(ISNUMBER(C7),ISNUMBER(D7),C7>0),D7/C7-1,"")`。明細の行高は 25 pt を目安に広げる。数値は右寄せ、後続の文字欄は左寄せで双方のインデント 1 を保つ。予測と実測の区切り幅・統計量・対象が合わない場合は、比較できるように集計し直した根拠を記す。欠測は空欄とし、比較できない枠は F にその理由を記す。
3. 完備した同じ対象期間の最大値を示す場合、末尾に集計行を追加する。A:B を結合して A に `BRT Total Text` の集計名を入れ、B に同じ上罫線を設定する。C・D はそれぞれの MAX と `BRT Total Count`、E は予測最大が正の場合に実測最大÷予測最大−1 と `BRT Total Variance`、F は `BRT Total Text` で両方のピーク枠を記す。最大値の差とピーク枠の時刻差を分け、同率の場合は該当枠を明示する。必要な注記は次行の A:F を結合して `BRT Note` を使い、行高を調整する。
4. A4 横、横 1 ページ・縦自動、1〜6 行目を繰り返す。印刷範囲は最終使用行まで。集計が単独で次頁に出る場合は行高か改ページ位置を調整する。数式は `bin/recalc`、印刷は `bin/render` で、数枠の表と複数頁の表の全頁を確認する。管理番号・日付・作成者の末尾と、E・F の間隔を確認する。

### On-call duty exchanges

1. `Duty exchanges` シートの B3 に完全な番号、E3 に作成者、B4 に発行日、E4 に対象月と `Europe/London` を入れる。B3:C3、E3:F3、B4:C4、E4:F4 は結合済み。見本では B3 に `BRT-OX-20250509-001`、B4 に `09 May 2025`、E3 に `Daniel Jennings`、E4 に `June 2025 • Europe/London` を入れている。
2. 7 行目から実際の交代枠だけを追加する。A は `BRT Count`、B・C は英国現地での開始と終了の実日時を `BRT Rota Time` で表示し、日付をまたぐ場合も両方の日付を残す。D は `BRT Text` で `BST` または `GMT` を入れる。切替をまたぐ枠は D に開始と終了の時間帯を順に示す（例 `BST → GMT`）。E・F は `BRT Text` で旧担当と確定担当。日時・文字は左インデント 1、行番号は右インデント 1。行高は 25 pt を目安にし、担当名が折り返す場合は広げる。
3. 交代枠の集計が必要なら最後の明細の次に行を足し、A に `=COUNT(A7:A<最終明細行>)` を `BRT Total Count` で設定する。B:F を結合し、B に `BRT Total Text` で何を数えたかを書き、結合後の C:F に B と同じ上罫線を設定する。注記を追加するときは次行の A:F を結合して A に `BRT Note` を使い、折返しを見て行高を調整する。
4. A4 横、横 1 ページ・縦自動、1〜6 行を繰り返す。印刷範囲を `A1:F<最後に使った行>` に広げる。式を入れた場合は `bin/recalc` を使い、`bin/render` で全ページを確認する。

### Duty handover receipt check

1. `Handover receipts` シートの B3:C3 に完全な `HR` 番号（例 `BRT-HR-20250919-001`）、E3:H3 に作成者、B4:C4 に Excel の発行日、E4:H4 にサービス・点検対象期間・時刻の基準を入れる。それぞれ結合範囲の左上に値を入れる。
2. 7 行目から交代の記録を 1 行ずつ入れる。A は照合順の整数（`BRT Count`）。B:D は未確認事項・送り手・受け手、H は受領の根拠と次回確認の担当（`BRT Text`）。E:G は順に送信・受領・次回確認の Excel UTC 日時値（`BRT UTC Time`、`dd mmm yyyy hh:mm`）。時刻付きの返答が確認できないときは F を空欄にし、H に確認できた記録と担当を書く。A は右インデント 1、B:H は左インデント 1。明細の行高は 34 pt を目安に折返しに合わせる。
3. 時刻付き受領の集計が必要なら最終明細の直後で A:E を結合し、A に集計名、F に `=COUNT(F7:F<最終明細行>)`、G:H を結合して G に集計条件を入れる。A・G は `BRT Total Text`、F は `BRT Total Count`。結合後の B:E・H にも上罫線を設定する。注記は次の行の A:H を結合し、`BRT Note` で入れる。
4. 印刷範囲は `A1:H<最終使用行>`。A4 横、横 1 ページ・縦自動、1〜6 行を繰り返す。集計式は `bin/recalc` で再計算する。`bin/render` で番号全文、番号列と右隣の間隔、続頁の列見出し、最後の明細と集計・注記を確認し、必要なら行高や改ページ位置を調整する。

### Weekend duty leave overlap

1. `Leave overlap` シートで C3 に完全な番号、C4 に Excel 日付、F3 に作成者、F4 に対象期間と `Europe/London` を入れる。C3:D3、C4:D4、F3:I3、F4:I4 は結合済み。左上のセルに値だけを入れる。管理欄は折返し付きで行高 26 pt。長い対象期間は 4 行目を広げる。
2. 7 行目から実際の枠を 1 行ずつ追加する。A は `BRT Count`、B・C は現地の開始・終了を Excel 日時で入れて `BRT Rota Time`、D:I は `BRT Text`。D は `BST` または `GMT`。切替をまたぐ場合は開始・終了の順に `BST → GMT` のように記す。数値は右寄せ、文字と日時は左寄せでインデント 1 を保つ。明細は行高 42 pt を目安に、条件の折返しに合わせて調整する。
3. E は予定の一次担当、F は照合対象の相互代行候補、G は承諾後に実際に枠を持つ担当。H に代行可否を記し、休暇が重なった行は `Leave overlaps` とする。I に承諾の根拠と適用条件を書く。承諾待ちなら G は空欄のままとし、H・I に確認待ちの状態と次の確認を記す。
4. 重複の集計が必要なら、最終明細の直後に A を `BRT Total Count` とし、`=COUNTIF(H7:H<最終明細行>,"Leave overlaps")` で件数を出す。B:I を結合し、B に集計名と `BRT Total Text`、C:I に同じ上罫線を適用する。行高は 24 pt を目安にする。全体注記は次行で A:I を結合し、A に `BRT Note` を適用して行高を調整する。
5. A4 横、横 1 ページ・縦自動、1〜6 行を繰り返す。印刷範囲は A1:I と実際の最終行まで。集計が単独ページに出る場合は明細の行高か改ページ位置を調整し、最終明細と同じページに載せる。式は `bin/recalc`、印刷は `bin/render` で全ページを確認する。

### Ticket archive interval comparison

1. `Interval comparison` シートの B3 に完全な番号（例 `BRT-IC-20240920-001`）、E3 に発行者、B4 に Excel の日付、E4 に観測日と対象を入れる。B3:C3、B4:C4、E3:F3、E4:F4 は結合済み。管理欄の入力先は Noto Sans CJK JP 10 pt、青灰、折返し付き。4 行目の高さは対象が 2 行になる場合に 33 pt を目安に広げる。
2. 7 行目から、間隔ごとに重ならない観測枠を 1 行ずつ入れる。A に通し番号、B に候補間隔（分）、C に日付と UTC の開始・終了、D に観測開始数、E にそのうち前回の書込みが続いていた開始数、F に根拠・追跡結果。A・B・D・E は `BRT Count`（整数、右寄せ）、C・F は `BRT Text`（左寄せ、インデント 1）。明細は 25 pt を目安にし、折り返す場合は広げる。観測枠を細分した版では、同じ観測の全枠集計行を明細に混ぜない。重複数が分からない場合は E を空欄にし、F に理由を記す。
3. 最終明細の次から候補別の集計行を作る。A:C を結合し A に `BRT Total Text`、D・E に `BRT Total Count`、F に `BRT Total Text`。結合後の B・C にも A と同じ上罫線を付ける。例えば 7〜8 行目が明細の場合、10 分案の D は `=SUMIF(B7:B8,10,D7:D8)`、E は `=IF(COUNTIFS(B7:B8,10,E7:E8,"")>0,"",SUMIF(B7:B8,10,E7:E8))`。B・D の値は全明細で確認してから集計し、E の空欄を 0 として表示しない。F に比較対象または負荷試験への扱いを入れる。
4. 集計直後に A:F を結合した `BRT Note` の行を作り、重複の判定、欠けている観測値の扱い、運行側に示す復旧点の扱いを記す。高さは集計 25 pt、注記 30 pt を目安に調整する。印刷は A4 横、横 1 ページ・縦自動、1〜6 行を繰り返し、範囲を注記までとする。集計と注記が明細から離れる場合は行高か改ページ位置を調整する。`bin/recalc` で集計値を保存し、`bin/render` で全ページを見る。

### Ticket archive recovery point comparison

1. `Recovery points` シートを開く。B3 に完全な番号（例 `BRT-RP-20260511-001`）、E3 に作成者、B4 に Excel の日付、E4 に対象と点検日を入れる。B3:C3、E3:F3、B4:C4、E4:F4 は結合済み。管理欄は折返し付きで、行高は 26 pt。対象が長い場合は 4 行目を広げる。
2. 7 行目から実際の確認ごとに行を追加する。A は `BRT Count` の行番号。B・C は原稿で確認した基準時刻と復旧点を UTC にそろえ、日付付きの Excel 日時を `BRT UTC Time` で表示する。D は復旧点の古さ（分）、E は目標（分）で、どちらも `BRT Count`。分までの証拠を照合する場合、D7 は `=ROUND((B7-C7)*1440,0)`。復旧点が基準時刻以前であることを照合してから、F に `BRT Text` で判定を書く。D が E 以下なら目標内。明細は高さ 25 pt を目安にし、右寄せの数値と次の左寄せ列にインデント 1 を保つ。
3. 一覧で最大の古さを示す場合は最後の明細の次に A:C を結合して A に `BRT Total Text` の集計名、D に `BRT Total Count` で D 列の MAX、F に `BRT Total Text` で対象範囲を入れる。結合後の B・C と空の E の上罫線を A とそろえる。古さの単純合計は行わない。注記を付ける場合は次の行で A:F を結合して A に `BRT Note` を適用する。集計・注記は高さ 25 pt を目安に折返しに合わせて調整する。
4. A4 横、横 1 ページ・縦自動、1〜6 行を繰り返す。印刷範囲は最終使用行まで。集計が単独のページに出る場合は行高か改ページ位置を調整する。数式を使ったブックは `bin/recalc` で結果を保存し、`bin/render` で全ページを確認する。

### Refund and booking reconciliation

型のシート上の表題とブックの内部表題は `Refund and booking reconciliation`。シート上の表題を変更する場合は、保存前にブックの内部表題（openpyxl の `workbook.properties.title`）も同じ値にする。

1. `Reconciliation` シートの B3 に管理番号、E3 に作成者、B4 に発行日、E4 に対象と UTC の照合時点を入れる。対象・照合時点が複数行になる場合は 4 行目を広げる。
2. 7 行目から返金予定日（UTC）ごとに A に日付、B に遅延返金件数、C にそのうち予約と突合できた件数、D に決済事業者への提出を確認した件数を入力する。E は提出待ち `=B7-D7`、F は対応する予約が見つからない件数 `=B7-C7`。差分の算出は全対象を照合済みの場合に行い、照合中の値を 0 として扱わない。A は `BRT Date`、B:F は `BRT Count`。
3. 最終明細の直後に A を `BRT Total Text`、B:F を `BRT Total Count` として列ごとに SUM を入れる。全体にかかる注記は次行の A:F を結合し `BRT Note` を用いる。返金の提出と着金の違いを明記する。A4 横、横 1 ページ・縦自動、1〜6 行を繰り返し、実際の最終行までを印刷範囲にする。 `bin/recalc` で計算結果を保存し、 `bin/render` で全ページを確認する。

- 提出待ち分の再確認には同じ型の管理欄・集計書式を使い、予約突合の見出しと式を提出確認用に置き換える。E4 に照合時点、A に集計の区分、B に件数、C に確認済み提出日（あれば）、D に当該版で提出として数えた件数、E に B−D の提出待ち、F に採否の根拠を記す。原稿の指定に従って訂正セルを示し、件数の列だけを合算する。表題と内部表題を揃え、印刷設定と再計算は共通手順に従う。

### Identity access and recipients

1. `Access and recipients` シートを開く。B3 に `BRT-AR-YYYYMMDD-連番3桁` の完全な番号、E3 に作成者、B4 に Excel の日付値で発行日、E4 に点検の対象と観察日の UTC 範囲を入れる。番号は発行日ごとの採番を台帳で共有する。シート表題を変える場合はブックの内部表題も揃える。
2. 7 行目から A に確認項目、B に観察日時（UTC）、C に操作者または想定する受領者、D に観察した操作または実際の受領者、E に判定、F に根拠や確認時点を入れる。明細は `BRT Text` を使い、操作のみを確認する行と配送を確認する行を分ける。UTC がメタデータ欄だけに頼らず読めるようにし、未着時はどの時点まで確認したかを示す。
3. A4 横、横 1 ページ・縦自動、1〜6 行を繰り返す。注記を置く場合は明細の次の行で A:F を結合し `BRT Note` を使う。折返しに合わせた行高を設定し、注記を含む最終行まで印刷範囲に入れる。

### Boundary sensitivity

1. `Boundary sensitivity` を開き、B3 に台帳で採番した `BRT-SC-YYYYMMDD-連番3桁`、E3 に作成者、B4 に発行日、E4 に対象と UTC の範囲を入れる。必要に応じて管理欄の行高を増やす。
2. 7 行目から A に割当てまたは観測区分、B に UTC 枠または比較群、C・D に対象試行数と失敗数、E に両方が判明し分母が正のときの `D/C`、F に根拠または仮定を入れる。A・B・F は `BRT Text`、C・D は `BRT Count`、E は `BRT Rate`（小数 2 桁の百分率）を使う。経路への割当てが未確認の観測枠は、根拠欄で経路別の分母が不明と明記する。
3. 観測値と割当てケースをそれぞれ独立した行群にし、各群の末尾で C・D をその群の明細だけから集計し、E の率は集計した件数で計算する。集計欄は `BRT Total Text`・`BRT Total Count`・`BRT Total Rate`。原稿に注記があれば A:F を結合して `BRT Note` を使う。行高は折返しに合わせて調整し、印刷の範囲を最終行まで広げる。A4 横、横 1 ページ・縦自動、1〜6 行目を繰り返す。集計・注記が明細群から離れないようにし、`bin/recalc` と `bin/render` で全頁を確認する。

### Shadow read dispositions

1. `Dispositions` シートを開く。B3 に `BRT-SR-YYYYMMDD-連番3桁` の集計表番号、E3 に作成者、B4 に発行日、E4 にサービスと照合枠（UTC）を入れる。文書番号は発行日ごとの採番を台帳で共有する。
2. 7 行目から判定ごとに 1 行を入れる。A は判定区分、B は照合対象数、C は読取り比較数、D は初回に表示差が出た数、E は時刻を合わせた後の判定、F は根拠または取扱い。B:D を `BRT Count`、A・E・F を `BRT Text` とする。対象内の未抽出行では C・D に 0 を入れ、E で照合外と示す。
3. 明細の直後に B:D の SUM を入れ、数値に `BRT Total Count`、A の集計名に `BRT Total Text` を使う。注記は次の行で A:F を結合し `BRT Note` を適用する。A4 横、横 1 ページ、縦は自動、繰返しは 1〜6 行。注記の行高を調整し、最終行を印刷範囲に含める。

### Desk report classification

1. `Desk reports` の B3 に完全な `BRT-DR-YYYYMMDD-連番3桁` と版、E3 に作成者、B4 に発行日、E4 に対象と GMT の範囲を入れる。
2. 行 7 以降の A に分類、B・C に速報と照会後の報告件数、D に照会後から速報を引く式（`=C7-B7`）、E に時刻または根拠、F に分類の取扱いを入れる。B:D は `BRT Count`、D の表示は `+0;-0;0`、A・E・F は `BRT Text` とする。速報の保留を数値欄へ混ぜず、F に理由を書く。
3. 明細直後の集計行は B:D に各列の SUM を使い、`BRT Total Count` と `BRT Total Text` を適用する。以降に注記があれば A:F を結合し `BRT Note` を使う。行高を折返しに合わせ、見出しの繰返しを 1〜6 行、印刷範囲を最終使用行までとし、`bin/recalc` と `bin/render` で確認する。

### Travel claim reconciliation

1. `Claim check` シートの B3 に照合表の完全な番号、E3 に作成者、B4 に発行日、E4 に申請番号を入れる。A4 横、横 1 ページ・縦自動。1〜6 行目を各ページに繰り返す。
2. 7 行目から A に申請行 ID、B に費目と日付、F に証憑番号・扱い・理由を `BRT Text` で入れる。C の元の申請額と D の訂正後の額には `BRT Money` を使う。E の差額は `=D7-C7` と `BRT Signed Money` を使い、正値 `+16.00`、負値 `-168.00`、零 `0.00` のように表示する。取下げ行は元の金額と証憑を残し、訂正額を 0.00 にする。
3. 明細直後に合計行を置き、C:E に各列の SUM を入れる。C:D は `BRT Total Money`、E は `BRT Total Signed Money`、A:B と F は `BRT Total Text` を使う。折返しに合わせて行高を確保し、注記を挿入する場合は A:F を結合して `BRT Note` を使う。印刷範囲を最終使用行まで設定し、再計算後に確認する。

### Reserve capacity payment and usage

1. `Reserve periods` シートを開き、結合セルの左上 B3、E3、B4、E4 に完全な `PR` 番号、作成者、Excel の日付値で発行日、照合範囲を入れる。管理欄が折り返すときは行高を調整する。
2. 7 行目から見積の予約と利用月の組み合わせごとに 1 行を作る。A に支払月、B に利用月を各月初の Excel 日付値と `BRT Month` で入れる。C に利用日別集計と照合した日数を `BRT Count`、D に支払見込み、E にその利用月の金額を `BRT Money`、F に見積番号と利用期間または照合根拠を `BRT Text` で入れる。同一予約が複数の利用月に渡るときは支払月を各行に載せ、D の支払見込みは最初の行に全額を入れ、以降の行の D は空欄にする。1 件の 12 月支払見込み GBP 1,050 を、利用見込みの 12 月 GBP 700 と翌年 1 月 GBP 350 に対応させる。
3. 最終明細の直後で A:C を結合して集計名を `BRT Total Text` で表示し、B:C に同じ上罫線を設定する。D と E はそれぞれ列の SUM と `BRT Total Money`、F は `BRT Total Text`。各利用月の金額は B 列と E 列で照合する。利用日数は予約ごとの明細で確認する。直後の A:F を結合し `BRT Note` で金額の月の取り方や年末当番向けの容量の扱いを補足する。
4. 明細・集計・注記の行高は 25 pt を目安に、根拠欄や注記の折返しに合わせて広げる。数値と右隣の文字のインデント 1 を保つ。印刷範囲は A1:F の最終使用行まで延ばす。A4 横、横 1 ページ・縦自動で 1〜6 行を繰り返す。集計・注記が単独で次頁に送られる場合は改ページ位置を調整する。`bin/recalc` と `bin/render` で確認する。

### Overflow usage check

1. `Usage check` の B3、E3、B4、E4 に完全な `CP` 番号、作成者、発行日、照合範囲を入れる。行 7 から A に明細の版、B:C に日付付きの Excel UTC 日時値（表示形式 `dd mmm yyyy hh:mm`）、D に `=ROUND((C7-B7)*1440,0)`、E に GBP/分、F に `=ROUND(D7*E7,2)`、G に明細番号と照合根拠を入れる。各版の行で式の参照行を合わせる。A・G に `BRT Text`、B:C に `BRT UTC Time`、D に `BRT Count`、E:F に `BRT Money` を使う。
2. 比較の最終行は訂正版から元の版を引く。D と F に差分の式を入れ、`BRT Total Count` と `BRT Total Money` の数値形式をそれぞれ `+0;-0;0` と `+0.00;-0.00;0.00` に設定する。比較は版の差なので合計しない。注記は A:G を結合し `BRT Note` を使う。見出しの繰返しは 1〜6 行として、最終使用行まで印刷範囲に含める。行高を折返しに合わせ、`bin/recalc` と `bin/render` で確認する。

## PowerPoint

`brt-reliability-briefing.pptx` を開き、共通マスターから目的のレイアウトでスライドを追加する。既定の題は青、本文は青灰。図の説明文は図注の欄に置ける。全 5 レイアウトの右下にある `Document reference`（idx 9）に、完全な番号（例 `BRT-RB-20260714-001`）を入力する。表紙の管理欄と全スライドの右下に同じ番号を使う。python-pptx では `slide.placeholders[9].text = reference` で入力し、サイズ・書式は型から引き継ぐ。

番号欄の**左上**は、スライド左上から右へ 10.38、下へ 7.00 インチ。幅 2.30、高さ 0.32 インチで、ボックスの右端は x=12.68（スライド右端から約 0.65 インチ内側）。左右の内側余白は各 0.08 インチで、有効幅は 2.14 インチ。Noto Sans CJK JP 10 pt、青灰 `#242D3B`、右寄せ・上下中央、1 行固定で、番号末尾はスライド右端から約 0.73 インチ内側にそろう。

| レイアウト | 入力先 |
|---|---|
| Cover | idx 0 に題（37 pt）、idx 1 に管理欄（18 pt）。1 行目に完全な文書番号、2 行目に日付と作成者 |
| Heading and body | idx 0 に題（29 pt）、idx 1 に本文（22 pt） |
| Two columns | idx 0 に題、idx 1 と 2 に左・右の本文（20 pt） |
| Table | idx 0 に題、idx 1 に表。openpyxl で作った表を貼る場合も、実データ行だけを入れる。python-pptx では `placeholders[1].insert_table(行数, 列数)` |
| Figure | idx 0 に題、idx 1 に図（枠 11.90 × 3.825 インチ）、idx 2 に図注（14 pt）。挿入時に図の文字や凡例が裁ち落とされないよう元画像の縦横比を枠に合わせる |

Faregate の担当者向け説明では、左右の欄で Matthew の経路復帰と Daniel の決済監視の担当を示す。時刻の表では、経路復帰と決済成功確認を別々の UTC の記録として扱う。図では初回の観測が抜けた区間と、再演習で担当者を配置した時点を示す。

Fairfield の勤務前説明では、表紙に対象と管理欄、本文に演習中の判断、左右欄に昼番・遅番の担当、表に対象の引渡しケース、図に発信役と窓口席の関係を入れられる。勤務が続く窓口では従来の受領手順を示す。演習の指示と聞取り後の取決めは、説明の発行時点に合わせる。

事後報告の引渡し教材では、発行期限と残っている根拠、正式発行を引き受ける人、休暇前に返事を確認する人が分かるようにする。図に時刻を使う場合は UK local と UTC を明示する。教材の具体例と中間面談で確認した実績を区別する。

当番引継ぎの読合せでは、本文に受領と判断する根拠、左右欄に送り手と受け手の作業を入れる。表で送信記入・時刻付き返答・聞取りの用途を整理し、図で予定交代から返答までの次回確認の担当を示す。未確認事項の証跡の扱いは原稿に従う。

年末容量費用の説明では、本文に年末当番向けの容量を維持する判断、左右欄に支払見込みと利用見込み、表に利用月別金額を置ける。図には系列ごとの月と GBP の単位が分かる費用推移を入れ、支払月と利用月を区別する。

表の先頭行は青地 `#233E8B` に白の太字、明細は白地に濃い青灰。表の文字は 17 pt、左右のセル余白は約 0.19 インチを目安とする。右寄せの数値の次に左寄せの文字を置くときも、この余白を保つ。載せきれない表は後続のスライドに分け、同じ列名を表示する。間隔候補の選定では、観測条件、両候補の扱い、重複数とその母数、開始と完了の二段図、運行側に示す復旧点の扱いを入れる。

## TeX

- BRT・Fairfield・Palmer・RJS・Westbury の TeX 型は、英語の曲線形単引用符（U+2018、U+2019）を欧文フォントで組む。原稿の `recipient’s` などはそのまま入力し、PDF で語中に空白が入らず検索・コピーできることを確認する。

- 原稿用の `.tex` で `\documentclass{brt-customer-update}` を指定する。本文の先頭で `\BRTUpdate{題}{完全な文書番号}{発行日}{作成者}` を呼ぶ。青い表題は 25 pt、左揃えで、左右 23 mm の余白の内側で語間から折り返す。小見出しは `\BRTSection{見出し}`、注記は `\BRTNote{注記}`。
- 時間帯や確認項目に表が必要なら `BRTEvents` 環境に実際の `番号 & 項目 & 説明 \\` を入れる。先頭列は右寄せで、文字列との間には 5 mm の間隔がある。青地白字の見出しは改ページ後も繰り返す。顧客向けの日付や件数はコピーして照合する。
- 表全体にかかる注記は、最終明細を `\\*` で終え、表の中の次行に `\BRTEventNote{注記}` を入れる。最終明細と注記を同じページに載せる。本文中の注記には `\BRTNote` を使う。
- リポジトリ直下で `TEXINPUTS="$PWD/templates/p02-site-reliability-engineer:"` を環境変数に設定し、`bin/tex 入力.tex 出力.pdf`、続けて `bin/render 出力.pdf 画像ディレクトリ` を実行する。末尾のコロンで TeX の標準検索先を維持する。

### Westbury の乗務締切案内と BRT の回答

- Westbury Operations Desk の窓口集計票も同じ型のヘッダ・管理欄・フッタを用い、`WCC-DT-YYYYMMDD-連番3桁` を管理欄に入れる。表は対象の報告日・待ちの段階・受付／乗務締切（GMT）・120 秒時点の状況が読めるよう、集計票用の列見出しで組む。手書き訂正を載せた紙面を `bin/scan` に通す。

- Westbury 発行の案内は `\documentclass{westbury-crew-cutoff}` を指定し、冒頭で `\WCCCrewNotice{題}{完全な文書番号}{発行日}{発行者}` を呼ぶ。値だけを渡すと Reference、Issued、Issued by のラベルが付く。`\WCCSection` で Scope and time basis、Crew cutoff instructions、Questions from the desk を作り、適用範囲、締切を参照する手順と窓口の扱い、連絡先を入れる。
- 表を使うときは `WCCCrewWindows` に `番号 & 対象時間帯 & 窓口の扱い \\` を実際の明細分だけ入れる。番号を右寄せし、その右に 6 mm の間隔を取る。緑地白字の見出しは次のページでも繰り返す。表全体にかかる注記は最終明細を `\\*` で閉じ、直後の表内に `\WCCCrewNote{注記}` を置く。
- BRT の回答 PDF は `\BRTUpdate` の管理欄に `CU` の番号、発行日、Claire の氏名を値として渡す。`\BRTSection` で What we checked、What the desk can expect、Reporting window and reply を作る。確認範囲、結果と準備開始時刻の扱い、窓口から連絡してほしい時間帯と回答期限を入れる。合意済みの期限と回答経路は原稿に従う。確認項目が複数ある場合は上記の `BRTEvents` の手順を使う。

Westbury Operations Desk の返金照会概要にも `westbury-crew-cutoff.cls` の管理欄・ヘッダ・フッタを使う。管理番号は `WCC-RQ-YYYYMMDD-連番3桁`。本文は `\WCCSection` で窓口からの申告、BRT の提出確認、Support に依頼する内容を分ける。

### Palmer の予測・容量確認

- `\documentclass{palmer-capacity-forecast}` を指定し、`\PalmerReport{題}{完全な文書番号}{発行日}{作成者}{提出先}` を本文の先頭で呼ぶ。表題は 26 pt の左寄せで、管理欄と同じ幅で折り返す。発行者と提出先を別に示す。見出しは `\PalmerSection{見出し}`、注記は `\PalmerNote{注記}`。
- 根拠の一覧は `PalmerChecks` 環境に `番号 & 前提・確認項目 & 扱いまたは制約 \\` を 1 行ずつ入れる。番号は右寄せ、次列との間は 6 mm。濃い紫の表見出しを改ページ後も繰り返す。予測倍率の基準または実測余裕の条件を、数値と一緒に記す。ビルドと確認には上記と同じ `TEXINPUTS`・`bin/tex`・`bin/render` を使う。
- 比較の基準値など表全体にかかる注記は、最終明細を `\\*` で終え、表の中の次行に `\PalmerCheckNote{注記}` を入れる。最終明細と注記を同じページに載せる。
- 週末の時間帯別予測は `Coverage and rate basis`、`Forecast windows`、`Comparison and limitations` に対象と率の定義、予測の明細、実測との照合条件を書く。`PalmerWindows` に `開始日時 & 終了日時 & 予測率 & 想定条件 \\` を入れる。両端は日付付き UTC、率の単位と集計方法は本文に示す。率は右寄せで、後続の想定条件欄との間に 6 mm の間隔を取る。列見出しは続頁でも繰り返す。短い表と改ページする表の両方で、管理欄と全頁を確認する。
- 期間入り見積は `Coverage and rate basis` に予約対象・見積総額・支払対象月、`Reservation and usage periods` の `PalmerChecks` に明細番号・両端の日付を含む利用期間・当該期間の GBP 金額を入れる。`Comparison and limitations` に利用可能な条件を記す。管理欄にはラベルを含めず値だけを渡す。後続の BRT 照合では利用日別集計を使い、見積と同じ期間境界を確認する。

### Palmer の利用明細

- `\documentclass{palmer-usage-statement}` と `\PalmerUsageStatement{題}{明細番号}{版}{発行日}{作成者}{提出先}` を使う。新規明細番号は `PCS-US-YYYYMMDD-連番3桁`。同じ明細を差し替える場合は元の番号を維持し、版と発行日を更新する。予約見積番号は、利用明細番号と区別して対象欄に記す。
- `\PalmerSection` で `Reservation and billing basis` に予約の参照番号・対象・課金の起点と終点を、`Usage charges` に実際の利用明細を入れる。管理欄には値だけを渡す。
- `PalmerUsageLines` に `開始日時 & 終了日時 & 分数 & 単価 & 金額 \\` を 1 明細ずつ入れる。両端は日付付き UTC、単価・金額・合計は小数 2 桁。数値列は右寄せ。列見出しは改ページ後も繰り返す。
- 最終明細を `\\*` で終え、表の中で `\PalmerUsageTotal{合計金額}` を呼ぶ。明細にかかる短い訂正や注記があれば、直後に `\PalmerUsageNote{注記}` を置いて最終明細と合計と同じ頁に載せる。本文にかかる注記には表の外で `\PalmerNote` を使う。明細が少ない場合と複数頁にわたる場合の両方を組み、全頁で管理欄、列見出し、最終行とフッタを確認する。

### 引継ぎの再受講記録

- `\documentclass{brt-handover-retraining}` を指定し、`\BRTUpdate{題}{完全な文書番号}{発行日}{作成者}` で管理欄を入れる。見出しと注記は `\BRTSection` と `\BRTNote`。顧客説明の型と共通の BRT 書式を読み込み、社内部門名をフッタに表示する。
- `BRTEvents` には `段階 & 確認項目 & 証拠または結果 \\` を実際の確認項目ごとに入れる。初回演習で分かったこと、再受講で確認した結果、当番入りの条件と判断を時点ごとに記す。青地白字の列見出しは改ページ後も繰り返す。組版と確認は上記の `TEXINPUTS`・`bin/tex`・`bin/render` を使う。
- 表全体にかかる短い注記は、最終明細を `\\*` で終え、表の中の次行に `\BRTEventNote{注記}` を入れる。最終明細と注記が同じページに載る。本文にかかる注記は `\BRTNote` を使う。

### Passenger Identity の月次可用性報告

- `\documentclass{brt-monthly-availability}` を指定する。表題・管理欄は `\BRTUpdate{題}{完全な文書番号}{発行日}{作成者}`、節は `\BRTSection`、本文注記は `\BRTNote` を使う。
- `BRTAvailability` は `指標 & 値 & 根拠／扱い \\` の3列。中央列は右寄せで、青地白字の見出しは改ページ後も繰り返す。速報の暫定計上と確定版の根拠・報告判断は各原稿に従う。組版と確認には共通の `TEXINPUTS`・`bin/tex`・`bin/render` を使う。

### 休日当番の配布表

- `\documentclass{brt-weekend-duty-sheet}` を指定し、`\BRTUpdate{題}{完全な文書番号}{発行日}{作成者}` に値を入れる。`\BRTSection` で `Coverage and contact order`、`Friday readback`、`Duty windows` の順に節を作る。対象期間と連絡順、引継ぎ時点で未決の項目の状態・次の確認時刻・受領の条件、承諾を確認した当番枠を入れる。
- `BRTRotaWindows` は `番号 & 開始 & 終了 & 当番 & 合意済みの代行 & 引継ぎ要点 \\` の6列。開始と終了はそれぞれ `\BRTRotaTime{05 Jul}{17:00 BST}` の形式で入れる。英国現地時刻で両端の時間帯を書き、対象期間に年を明記する。代行の合意がない欄は `—` と表示し、その場合の連絡先は本文の連絡順に示す。番号の右に 5 mm の間隔があり、列の見出しは改ページ後も繰り返す。
- 組版と確認には共通の `TEXINPUTS`・`bin/tex`・`bin/render` を使う。引受け条件の MD、手控えの TXT、承諾の EML、部内連絡案内の HTML は各原稿から作り、該当する当番枠・交代時刻・連絡順を照合する。

### Passenger Identity の復旧演習

- 改善前の報告 PDF は `\documentclass{brt-recovery-exercise}` を指定する。冒頭の `\BRTUpdate{題}{完全な文書番号}{発行日}{作成者}`、節の `\BRTSection{見出し}`、本文注記の `\BRTNote{注記}` は BRT 共通。管理欄の発行日と、本文の実施日・UTC 時刻はそれぞれ原稿に従う。
- `BRTExerciseIntervals` に `区間 & 経過分 & 観察事項 \\` を入れる。分は右寄せで、観察事項との間に 6 mm の間隔がある。青地の列見出しを各ページに載せる。本文に計測の起点・終点、20 分の目標、判断を引き取る条件と権限点検の結果を記す。初回報告は発行時点の内容を保ち、同じ計測範囲での再演習との比較は `brt-reliability-briefing.pptx` にまとめる。どちらも演習として扱う。
- 目標時間と計測範囲など表全体にかかる注記は、最終明細を `\\*` で終え、表の中の次行に `\BRTExerciseNote{注記}` を入れる。最終明細と注記を同じページに載せる。

### RJS の立会い所見

- `\documentclass{rjs-storage-witness}` を指定し、`\RJSWitnessReport{題}{完全な文書番号}{発行日}{立会い担当者}{提出先}` で管理欄を入れる。表題は 24 pt の左揃えで、管理欄と同じ幅（左余白 22 mm、右余白 24 mm）で折り返す。見出しは `\RJSSection{見出し}`、本文注記は `\RJSNote{注記}`。
- `RJSObservations` には `番号 & 照合した根拠 & 立会い所見 \\` を入れる。番号は右寄せで、隣の左寄せ欄との間に 10 pt の余白がある。所見の列見出しは改ページ後も出る。表の注記は最終明細を `\\*` で閉じ、表の中の次の行に `\RJSObservationNote{注記}` を入れる。下罫線は型が表の最後に引く。最終明細、注記、下罫線が同じページに収まることを確認する。`TEXINPUTS` を上記と同じように指定し、`bin/tex` と `bin/render` を使う。

- 間隔の比較所見では `Observation conditions`、`Observed overlaps`、`Follow-up` に、各候補の観測枠、重複の判定と追跡結果、次の試験と運行側に示す復旧点の扱いを書く。表には新しい書込みの開始と前回の書込みの完了を区別して記す。

### Fairfield の窓口受付記録

- `\documentclass{fairfield-desk-receipt}` を指定し、冒頭で `\FairfieldReceipt{題}{完全な文書番号}{発行日}{記録者}{演習名}` を呼ぶ。表題は 23 pt、左揃えで折り返す。節は `\FairfieldSection{見出し}`、本文の注記は `\FairfieldNote{注記}`。
- `FairfieldReceipts` に `連絡順 & 窓口名 & 受領時刻（UTC） & 受領記録または例外 \\` を入れる。番号列は右寄せ、窓口名との間隔は 6 mm。明細は確認した窓口分だけ作り、見出しは改ページ後も繰り返す。時刻は発信・着信・受領のうち記録が実際に表すものを照合し、判明していない受領時刻は未確認と示す。
- 表全体の注記を付ける場合は最終明細を `\\*` で閉じ、次行に `\FairfieldReceiptNote{注記}` を入れる。最終明細と注記は同じページに載る。初回の 7 分の遅れと再演習の最終窓口までの所要 2 分は別の指標として記す。組版と確認は上記の `TEXINPUTS`・`bin/tex`・`bin/render` を使う。
- 交代の机上確認では、`\FairfieldSection` で `Receipt at the desk` と `Handover readback` を作る。最初の節に窓口への到着時刻と到着時の担当、次の節に発信役へ復唱した時刻と受領者を別々に記す。書込みを受ける票は原稿にある記入項目だけを印字し、その項目に十分な余白を取って原紙を組む。手書きの内容は原稿に従って imagegen で原紙に加え、`bin/scan` に通す。印字部分と書込みの両方が読めることを画像で照合する。
- 発券復帰の演習用控えと引渡し票には同じ `\FairfieldReceipt` の管理欄、切符マーク、配色、フッタを使う。表は用途ごとの原稿の列名で組む。受付控えは受付参照・窓口・受付 UTC、発券控えは受付参照・発券控え番号・根拠、引渡し票は受付参照と窓口の印字に加え、状態・処置・時刻を手で書く余白を確保する。上部の復帰許可欄と明細の発券根拠欄を分け、書込み前の紙は作業フォルダに置く。

### Fairfield の勤務交代抜粋

- 同じ `fairfield-desk-receipt` クラスを開き、`\FairfieldShiftExtract{題}{完全な文書番号}{発行日}{作成者}{対象期間}` で管理欄を組む。ラベルは型が印字するので値だけを渡す。`\FairfieldSection` で `Scope and local time` と `Day to late cover` を作る。本文には抜粋の対象と、交代時刻の意味、担当が続く場合の扱いを記す。
- `FairfieldShiftRows` に `番号 & 窓口 & 交代日時（GMT） & 昼番 & 遅番 \\` を入れる。番号は右寄せ、次列との間隔は 6 mm。担当が続く行を含める場合は、その旨を交代欄に書く。表全体の注記は最後の明細を `\\*` で閉じ、直後に `\FairfieldShiftNote{注記}` を置く。注記と下罫線が最終明細と同じページに載ることを確認する。

### Henmere House の宿泊明細とカード領収書

- `\documentclass{henmere-house-folio}` と `\HenmereFolio{明細番号}{発行日}{宿泊者}{到着日}{出発日}` で明細を作る。管理欄に型がラベルを付けるので値だけを渡す。初頁に `Issued by Henmere House Accounts` が印字される。`HenmereEntries` に `日付 & 明細または決済の参照 & 請求額 & 入金額 \\` の順で明細を入れる。金額は GBP の小数 2 桁で、該当しない請求または入金の欄は空欄にする。
- 最終明細を `\\*` で閉じ、同じ表の直後に `\HenmereBalance{残額}` を置いてから `\end{HenmereEntries}` で閉じる。明細は自動で改ページされる。管理欄と先頭の明細を初頁に置き、続頁では明細番号と列見出しを繰り返す。残額は最終明細と同じ頁に一度だけ載る。2 明細と 43 明細の見本で、明細の日付・金額が全頁で読めることを `bin/tex` と `bin/render` で確認する。
- `bin/tex` は出力 PDF の文書情報を初期化する。見本では組版後に `bin/stamp 出力.pdf --author "Henmere House Accounts" --date 発行日時 --timezone Europe/London` をかけ、`pdfinfo` の Author を確認する。配布物は進行役が原稿の `author` を使って同じ工程を実行する。宿泊明細の原稿では `author` に `Henmere House Accounts` を指定する。
- カード領収書は `\documentclass[receipt]{henmere-house-folio}` と `\HenmereCardReceipt{領収書番号}{支払日}{明細番号}{GBP 金額}{決済結果}` で組む。明細書を縮小して流用せず、独立した購入控えとして出力する。手書き付きの行では印字を先にレンダリングし、原稿指定の丸と注記を足して `bin/scan` に通す。

### Finance の月末精算控え

- `\documentclass{brt-travel-close}` を指定し、冒頭に `\BRTTravelClose{題}{控え番号}{発行日}{発行者}{申請者}{申請番号}` を入れる。`\BRTSection` で照合と支給状況を分ける。
- `BRTTravelAmounts` に行または段階、扱い、GBP 金額を入れる。申請、取下げ、承認の差額が分かるようにし、支給状況は原稿にある時点の状態を書く。

## 成形後の確認

見本は実行ごとの作業フォルダに保存する。受入後に作業フォルダが削除されるため、ここには成形手順を記す。

- 容量比較と出張精算の見本では、差分列の正・負・零と集計行の符号を確認する。年末の支払月・利用月照合では `BRT-PR-20251219-001`、`19 Dec 2025`、`Daniel Jennings` のように管理欄をすべて埋め、短い表と改ページする表で、番号全文・続頁の見出し・最終明細に続く集計と注記を確認する。
- 乗務締切案内では `WCC-CN-20241104-001`、`04 Nov 2024`、`Stephen Cartledge` のように管理欄をすべて埋める。数行の表と改ページする表で、番号と隣の列の間隔、ページごとの列見出し、最終明細に続く注記、全ページのフッタを確かめる。
- BRT の回答と窓口説明案も完全な番号・発行日・作成者を入れる。各節の本文がそろっていることと、番号の末尾まで表示されることを確認する。回答 PDF に表がある場合は、明細が少ない場合と複数ページに及ぶ場合を上記の表の手順で成形し、全ページを確かめる。
