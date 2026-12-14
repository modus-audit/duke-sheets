use std::io::Cursor;

use duke_sheets_core::style::BorderLineStyle;
use duke_sheets_xlsx::XlsxReader;

#[test]
fn self_closing_empty_border_preserves_cell_border_indexes() {
    // Openpyxl writes A1's cleared border as <border/>, immediately before
    // the total border used by A2 and the medium bottom border used by A3.
    let workbook = XlsxReader::read(Cursor::new(include_bytes!("fixtures/empty-border.xlsx")))
        .expect("read workbook with cleared and total borders");
    let sheet = workbook.worksheet(0).unwrap();
    let ordinary = &sheet.cell_style_at(0, 0).unwrap().border;
    assert!(ordinary.top.is_none());
    assert!(ordinary.bottom.is_none());
    let total = &sheet.cell_style_at(1, 0).unwrap().border;
    assert_eq!(total.top.as_ref().unwrap().style, BorderLineStyle::Thin);
    assert_eq!(
        total.bottom.as_ref().unwrap().style,
        BorderLineStyle::Double
    );
    let following = &sheet.cell_style_at(2, 0).unwrap().border;
    assert_eq!(
        following.bottom.as_ref().unwrap().style,
        BorderLineStyle::Medium
    );
}
