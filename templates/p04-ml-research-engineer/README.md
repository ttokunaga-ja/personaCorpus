# Vanessa Nguyen の文書の型

## 型の一覧

| 名前 | 組織・使う人と用途 | ファイル | 見た目 |
|---|---|---|---|
| Annotation Guidelines | Mercer、Vanessa Nguyen・Fatima Rahman。受付文の正解ラベル判定基準、旧版・改訂版、判定可能／保留の対例 | `mercer-label-guide.docx` | US Letter 縦、独立表紙なし。研究室のヘッダ、節見出し、対例を並べられる横罫線表 |
| Research Memorandum | Mercer、Vanessa Nguyen。評価条件、仮説の採否、Michael Serrano への判断材料、Eric Sandoval に送る前の考察と原稿 | `mercer-research-note.docx` | US Letter 縦、独立表紙なし。題と発行情報に続けて、論点を短い節に分ける |
| Lab Meeting Record | Mercer、Vanessa Nguyen・Fatima Rahman。研究会で確認した根拠、決定、次に確かめる点 | `mercer-lab-record.docx` | US Letter 縦、独立表紙なし。共通のヘッダ、下部にページ番号 |
| Lab Meeting Deck | Mercer、Vanessa Nguyen。研究会で境界例、評価の母数、論点を説明 | `mercer-lab-meeting.pptx` | 16:9、白地にプラム色の題、細い上罫線と黄土色の下部マーク。1マスター・5レイアウト |
| Adjudication Worksheet | Mercer、Vanessa Nguyen・Fatima Rahman・Joshua Ramirez。判定結果、分割、比較条件の照合。Vanessa は旅費の手配比較と証憑突合にも使う | `mercer-adjudication.xlsx` | US Letter 横。白地、プラム色の列見出し、適用範囲・発行情報を印刷時に各頁に再掲 |
| Research Brief | Mercer、Vanessa Nguyen。研究計画、コレクション説明、再評価報告、誤分類の対例を直接 PDF に組む | `mercer-research-brief.cls` | US Letter 縦、独立表紙なし。Mercer の社名、二重罫線、番号・発行日・作成者、薄紫の表見出し |
| Inspection Record | Mercer、Joshua Ramirez・Emily Chen。原票と研究室で書き込んだ控えを照合する | `mercer-inspection-form.cls` | US Letter 縦。各頁に3つの正方形と社名、点検票番号・点検日・機器・場所、頁番号。欄見出しはプラム、本文は墨。最終頁に署名欄 |
| Independent Methods Review | Hartwell Evaluation Institute、Nicole Foster。独立した方法レビューの所見と対応の依頼。受領した PDF はこの Word 型から `bin/office-pdf` で出力 | `hartwell-methods-review.docx` | US Letter 縦、独立表紙なし。短くなる3本の水平線と機関名を中央に置き、青緑の単線とセリフ体を使う |
| Forum Circular | Applied Document Research Forum、Charlotte Pearson。企画委員会の投稿・参加登録案内と登録デスクの参加費領収書 | `adrf-submission-guide.cls` | US Letter 縦。左にフォーラム名、右に委員会名、銅色の細罫。紺のサンセリフ見出しとセリフ体の本文 |
| Research Cost Note | Dawson Industrial Documents Inc、Scott Marquez。共同研究の費目、見積の前提、別建て費用を説明する受領 PDF | `dawson-cost-note.cls` | US Letter 縦、表紙なし。左に社名、右に Research、青灰色の細罫、サンセリフの本文 |
| Travel Record | Mercer、Vanessa Nguyen・Imran Qureshi。社内の旅程、旅費申請と返却用のコメント付き申請 | `mercer-travel-record.docx` | US Letter 縦、表紙なし。Mercer のプラム色の書式と Research Administration のヘッダ・フッタ、時刻表と明細の横罫表 |
| Electronic Ticket Receipt | Westfold Air、Passenger Services。購入者に発行する航空券の明細 | `westfold-ticket-receipt.cls` | US Letter 縦。青いサンセリフの見出しと青緑の罫、乗客と発券情報、便・運賃の行 |
| Guest Folio | Seaward Court Hotel、フロント。退室時の宿泊明細 | `seaward-guest-folio.cls` | US Letter 縦。中央に緑のホテル名と短い罫、セリフ体の宿泊明細 |
| Cab Receipt | Juniper City Cab、乗務員。支払時に渡す紙の乗車控え | `juniper-cab-receipt.cls` | 白黒、細い紙面の囲みと等幅文字。US Letter の読取面に紙1枚ずつを置く |

## 2026年2月のフォーラム旅費

- Mercer の旅程と申請は Travel Record の題を置き換え、題の直下に `Record` スタイルの段落を追加して Document ID、Issued、Author を入れる。番号は `MDR-TRV-YYYYMMDD-TT-NN-RNN`（旅程 `IT`、申請 `CL`、照合表 `AW`）。申請の事務番号は本文の申請情報に入れ、型の版と区別する。金額は表の数値欄に右寄せし、Word の返却用コメントには確認者と日時を記録する。
- 手配比較と証憑突合には Adjudication Worksheet の6列と印刷設定を使う。証憑突合では D 列を金額、E 列を証憑番号、F 列をファイル内の位置にする。手配比較では D 列に直行案、F 列に乗継案の金額を入れ、E 列に条件の違いを書く。D 列は型の幅15を使う。金額明細は `Detail Count`、合計は `Total Count` を適用してから、どちらも数値書式を `"USD "#,##0.00` に変更する。金額列ごとに実際の明細範囲を参照する `SUM` を入れ、右隣の文字列には左インデント1を保つ。印刷プレビューで `USD 1,480.00` のような合計額が全文表示され、隣の証憑番号と間隔があることを確認する。
- 参加登録案内と領収書は `\ForumGuide{題}{発行日}{発行担当}` を使い、領収書は Registration Desk を発行担当として決済日、参加者、登録番号、数量・単価・受領額を記す。参加費領収書には Mercer の番号を付けない。
- 航空券の冒頭は `\WestfoldReceipt{乗客}{控え番号}{発行日}`、宿泊の冒頭は `\SeawardFolio{宿泊者}{フォリオ番号}{予約番号}{退室日}`。それぞれ `tabularx` と `booktabs` で明細と金額を組む。
- タクシーは `\JuniperReceipt{控え番号}{日付}{乗車時刻・区間・料金と払済額の本文}` を1頁ごとに使い、改ページで控えを分ける。元の紙以外の成果物は作らず、組版した中間PDFを作業フォルダから `bin/scan` に渡す。

## 2025年の短文評価の撤回と再評価

- 1月23日の指摘は Hartwell の型で組む。照合表には案件キーと分割を記録し、集計の単位を見出しに書く。指摘の84件は文書数。案件数を載せる場合は案件キーの重複を除いて数える。
- 4月17日の再評価報告は Mercer の Research Brief に組む。旧 macro-F1 0.851 には旧分割と撤回理由、新しい 0.832 には案件単位の分割と採点条件を添える。比較図でも旧値を撤回済みと明記する。
- 5月23日の台帳点検は Lab Meeting Deck を使う。点検した96件と出所不明で対象外にした4件を区別し、モデルの優劣は保留と記録する。

## 2026年の誤分類読み合わせと初稿点検

- 1月12日の読み違いの対例は Research Brief を使う。対の文面を同じ行に置き、否定がどの動作に掛かるかを本文で説明する。160件は Nicole Foster と読み合わせた誤分類の件数。否定表現に関わる41件を独立して示し、残る119件は文面ごとの根拠で扱う。
- 読み合わせ前の考察と書き直した初稿は Research Memorandum を使い、各文書にその時点の考察を残す。同じ文書の改版なら系列番号を保ち、Issued と版を更新する。4月23日の初稿点検は Eric Sandoval への提出を3週間延ばし、抜けていた比較条件6項目を Adjudication Worksheet の1シートにまとめる。
- Vanessa がまとめる文書には Mercer の型を使う。Nicole 自身の書面が原稿にある場合は Hartwell の型を使う。読み合わせ結果の CSV・TSV、棄却した解釈の MD、ボード写真、提出時期を伝える EML はそれぞれの形式で保存する。

## 2026年6月の保留閾値比較

- 指標定義の PDF は Research Brief、Emily Chen の条件点検を反映した DOCX は Research Memorandum、用途判断の研究会資料は Lab Meeting Deck を使う。
- 保留率は保留文書数を評価800文書で割る。誤分類捕捉率は保留に回った誤分類数を、保留適用前の予測の全誤分類数で割る。比較表と図では保留率18%・9%、誤分類捕捉率22%・15%を、それぞれ分母と並べて表示する。
- 用途採用は保留と記録する。閾値別の結果は CSV、判定の移動集計は TSV、見逃し例の読解は Markdown にまとめる。

## 2026年7月の M-14 / R184

- Measurements の条件表は Adjudication Worksheet、固定結果の PDF は Research Brief、説明順を見直した発表資料は Lab Meeting Deck を使う。文書種別は順に `AW`、`RM`、`LM`。
- 条件表と固定結果には、7月16日に確認した分割単位と採点単位、評価1,200文書、同じ評価集合での比較対象、F1 の計算・平均・丸めを記す。分類別の支持件数は参照ラベルごとに CSV にまとめ、比較条件と結果は TSV に揃える。F1 0.873 と比較差0.021は7月の条件と並べ、2025年4月の0.832を引用する場合は別の評価935文書の値と明記する。
- 発表では評価集合と比較条件を結果より先に示す。発表図の PNG には軸・指標の尺度・評価母数を入れ、図と説明を Michael Serrano が認めた範囲に揃える。Correspondence の許可メールは EML、Desktop の想定質問は TXT として保存する。用途への採用判断は別に扱う。

## 組織・文書番号

- **Mercer**。右上へ上がる3つの正方形と社名。プラム `#593875` を題、節、罫線に、黄土 `#A56720` を3つ目の正方形や短い罫線に、墨 `#242331` を本文に使う。淡いプラム `#EFE9F4` は表見出しや集計の背景。英字は Liberation Sans、日本語が必要な箇所は Noto Sans CJK JP。成果物の文面は英語。
- **Hartwell**。幅の違う水平線3本と機関名。青緑 `#245E65`、本文の濃紺 `#233746`、青緑の淡色 `#E6F0EF`。英字は Liberation Serif、日本語が必要な箇所は Noto Serif CJK JP。
- Mercer の短文受付意図分類は `MDR-STI-YYYYMMDD-TT-NN-RNN`。日付は系列の初版発行日、`TT` は文書種別、`NN` は同日・同種内の枝番。改版では末尾の版を進め、Issued 欄はその版の発行日にする。種別は研究計画 `RP`、文書集説明 `DD`、判定基準 `GD`、研究メモ `RM`、研究会記録 `LR`、研究会スライド `LM`、照合表 `AW`。例 `MDR-STI-20240513-GD-01-R02`（初版 May 13, 2024、改訂版の Issued は July 18, 2024）。
- 長文点検記録分類は `MDR-LDI`、低信頼度分類の保留判定（Confidence abstention）は `MDR-CA` を使う。日付、種別、枝番、版の付け方は共通。例 `MDR-CA-20260608-RM-01-R01`。
- Hartwell は同じ日付・枝番・改版の考え方で `HEI-YYYYMMDD-MR-NN-RNN`。例 `HEI-20250123-MR-01-R01`。研究文書の管理欄は Document ID、Issued、Author。Inspection Record は原票に記載する `PR-074` のような票番号で識別する。本文の日付は英語の月名、時刻を併記する文書では America/Los_Angeles を使う。

## Word

- 型の題を原稿の題に置き換え、その直下に `Record` で Document ID、Issued、Author を入力する。本文は `Normal` 11 pt、題は `Title` 27 pt、節は `Heading 1` 15 pt・`Heading 2` 12 pt。図表注は `Caption`。左右 .86 in。ヘッダとページ番号のフッタを使う。
- 表がある原稿では、実データの行だけを挿入して `Research Table` を適用する。「見出し行」を有効にし、見出し段落は `Table Labels`、文字は `Table Text`、右寄せの番号・件数は `Table Number` にする。列の左右に 144 twips の表セル余白が入る。見出しを各頁に繰り返す。対例の行はページ内に収め、番号／判定できる例／保留する例には .68／2.94／3.16 in を起点に内容に応じた幅を使う。1行に対の両方を入れる。
- 旧版にも同じ型を使い、原稿に記録された版・日付・その時点の判定基準をそれぞれ入れる。既定スタイル、表用段落、テーマは組織の書体に設定済み。

## Excel

1. `Adjudication` シートの **B3:C3**（Document ID）、**E3:F3**（Issued）、**B4:C4**（Author）、**E4:F4**（Scope）は結合済み。各左上に実値を入れる。日付は日付型で `mmm d, yyyy`。管理欄は24 pt高で折り返す。
2. A2 の題と5行目の列名を用途に合わせて置き換え、既存の題の書式と `Column Label` を維持する。案件の照合では Ref.／Case key／Partitions／Documents／Disposition／Evidence / notes を起点にする。6行目から実データの明細を作る。A列の参照番号、D列の件数は `Detail Count`（整数 `#,##0`、右寄せ）、B・C・E・F列は `Detail Text`（左寄せ、折返し、左インデント1）。見本の明細行は27 pt。文字がさらに折り返す場合は行高を上げる。参照番号の隣の文字列と件数の隣の措置が離れて見えるように、文字列の左インデントを維持する。
3. 合算に意味がある場合、最後の明細行の次に A:C を結合して集計名を置く。件数は D列に実範囲を参照する `SUM` を入れ `Total Count`、その他の集計セルは `Total Text`。見本の集計は24 pt高。注記は次の行の A:F を結合し `Print Note`、見本は27 pt。母数と集計範囲の関係や保留の扱いをここに書く。集計・注記の行は必要な場合に作る。
4. 印刷範囲を A1:F の最終使用行へ広げる。US Letter 横、幅1頁・高さ自動、1〜5行を各頁に再掲する。左下に研究部門名、右下に頁番号。行高を調整した後に全頁で番号・見出し・集計・注記を確認する。Excel の Normal、未入力の管理セル、明細・集計の名前付きスタイルは Liberation Sans。日本語の補助フォントはテーマに設定している。

条件表では A:F の見出しを Ref.／Comparison condition／Evidence source／Status／Draft location／What to verify とし、A列に `Detail Count`、B:F列に `Detail Text` を使う。長めの説明がある場合は39 ptを起点に、折返した末尾が出るまで行高を広げる。6項目を6〜11行に記入し、必要な注記があれば12行目の A:F を結合する。

## PowerPoint

型はスライド0枚。スライドの寸法は 13⅓ × 7.5 in（16:9）で、ファイル内部のスライド種別も `screen16x9`。挿入するスライドの用途に合わせて5つのレイアウトを選ぶ。タイトルは左寄せ。共通ロゴ・社名・上罫線・フッタはマスターから表示される。

保存時は、ファイルの作成者・更新者と作成・更新日時にも原稿の担当者と計画の日時を設定する。

| レイアウト | 入力先 |
|---|---|
| `Cover` | 48 pt の題と19 ptの管理欄。`Document ID 番号 \| Issued 発行日 \| Author 作成者` と1行に入力する |
| `Heading and Body` | 33 pt の題、23 pt の本文欄 |
| `Two Columns` | 題、21 pt の左右独立した本文欄。判定できる例と保留例を並べる |
| `Table` | 題、表プレースホルダ（idx 1）、表注（idx 2）。表は `insert_table`。先頭行はプラムに白字、明細は淡色に墨、見本は19 pt。左右のセル余白を各 .16 in 取り、数値を右寄せ、文字を左寄せにする |
| `Figure` | 題、画像プレースホルダ（idx 1）、右のキャプション（idx 2）。画像は `insert_picture`。16:9 の図版を用意し、図が切れないことを確認する |

## TeX

点検票は `\documentclass{mercer-inspection-form}` を使う。各頁を `\InspectionRecord{点検票番号}{点検日}{機器}{場所}` で始め、4つの引数に値だけを入れる。`Record`、`Inspection date`、`Equipment`、`Location` のラベルは型が印刷する。点検日は `March 9, 2026` の形式で入れる。各欄を `\InspectionSection{欄名}` で開き、その下に本文を組む。原稿の指定位置で `\newpage` を入れ、次頁も `\InspectionRecord` で始める。旧処置を再掲する文は本文段落として組む。最終頁の `\InspectionSignature{署名者}{時刻}` に署名者と現地時刻を入れる。

点検票は `bin/tex` で組み、`bin/render` で全頁の3つの正方形と社名、プラム `#593875` の欄見出し、墨 `#242331` の本文・管理欄・頁番号、最終頁の署名欄を確認する。書き込み入りの控えでは手書きの照合印と書き込みを作業フォルダ内の画像に重ね、`bin/scan` に通す。

Dawson の費目説明は `\documentclass{dawson-cost-note}` とし、冒頭を `\DawsonCostNote{題}{発行日}{作成者}{宛先}` で組む。費目表は `longtable` と `booktabs` の横罫を使い、日数、日額、金額は右寄せにする。見積の前提と除外条件を表の後に置く。Mercer の文書番号は付けない。

フォーラムの案内は `\documentclass{adrf-submission-guide}` とし、冒頭を `\ForumGuide{題}{発行日}{発行担当}` で組む。本文は段落と `\section` を使い、投稿欄と受付条件を記す。Mercer のロゴ・文書番号は使わない。作業フォルダから型を参照して `bin/tex` で組む。

`\documentclass{mercer-research-brief}` とし、本文の先頭を `\MercerBrief{題}{Document ID}{Issued}{Author}` で組む。節は `\section` と `\subsection`。表は `longtable` にし、`\MercerTableHead{...}` と `\endhead` で淡色の見出しを各頁で繰り返す。文字列列は `L{幅}`、件数列は `R{幅}`。列の左右に 7 pt ずつ余白を取る。本文・セクション・管理欄・ヘッダ・フッタの各色はクラスで適用している。型を組版原稿と同じディレクトリに置くか、型のディレクトリを `TEXINPUTS` に含め、`bin/tex 原稿.tex 出力.pdf` で組む。

表の先頭の参照番号にも `R{幅}` を使う。PDF では管理欄の全文、数値と右隣の文字の間隔、表見出しの再掲を確認する。明示改ページや表の途中での改ページがある場合も、節見出しはプラム `#593875`、本文は墨 `#242331` で出力される。

英語の曲線アポストロフィと引用符は原稿どおり UTF-8 で入力できる。クラスは U+2018、U+2019、U+201C、U+201D を Liberation Sans で組み、英単語の内部に和欧文間隔が入るのを防ぐ。

仮説メモは Markdown、食い違いのデータ交換は CSV、研究会のボードは写真を使う。判定データを確認・印刷する必要がある場合は Excel の照合表を使い、CSV には印刷用の題や注記行を追加しない。

## 見本とレンダリング

見本と画像は、その回の作業フォルダに置く。作業フォルダは batch の受入・破棄時に削除されるため、確認した入力と画像の一覧も同じフォルダに置く。
