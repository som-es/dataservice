-- This file should undo anything in `up.sql`
delete from seat_history a using seat_history b
where a.id > b.id
    and (a.delegate_id, a.seat_col, a.seat_row, a.council, a.gp) = (b.delegate_id, b.seat_col, b.seat_row, b.council, b.gp);
alter table seat_history add unique (delegate_id, seat_col, seat_row, council, gp);
