use payments_csv::{CsvError, CsvInput, write_accounts};
use payments_domain::{
    Account, AccountStatus, Amount, ClientId, Command, DomainError, TransactionId,
};
use std::{
    error::Error,
    io::{self, Read, Write},
};

#[test]
fn reads_all_commands_with_trimmed_fields_and_optional_reference_amounts() {
    let input = b" type , client , tx , amount \n deposit , 65535 , 4294967295 , 1.2 \nwithdrawal,0,0,0.0001\ndispute,1,7\nresolve,1,7,\nchargeback,1,7,ignored\n";
    let commands = CsvInput::new(&input[..])
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        commands,
        vec![
            Command::Deposit {
                client: ClientId(u16::MAX),
                tx: TransactionId(u32::MAX),
                amount: Amount::parse("1.2000").unwrap()
            },
            Command::Withdrawal {
                client: ClientId(0),
                tx: TransactionId(0),
                amount: Amount::parse("0.0001").unwrap()
            },
            Command::Dispute {
                client: ClientId(1),
                tx: TransactionId(7)
            },
            Command::Resolve {
                client: ClientId(1),
                tx: TransactionId(7)
            },
            Command::Chargeback {
                client: ClientId(1),
                tx: TransactionId(7)
            },
        ]
    );
}

#[test]
fn accepts_decimal_forms_through_the_domain_limit() {
    for amount in ["1", "1.2", "1.2300", "7922816251426433759354395.0335"] {
        let input = format!("type,client,tx,amount\ndeposit,1,7,{amount}\n");
        assert_eq!(
            CsvInput::new(input.as_bytes())
                .unwrap()
                .next()
                .unwrap()
                .unwrap(),
            Command::Deposit {
                client: ClientId(1),
                tx: TransactionId(7),
                amount: Amount::parse(amount).unwrap()
            }
        );
    }
}

#[test]
fn rejects_invalid_headers_and_accepts_header_only_input() {
    for input in [
        "",
        "type,tx,client,amount\n",
        "type,client,tx\n",
        "Type,client,tx,amount\n",
        "type,client,tx,amount,extra\n",
    ] {
        assert!(
            matches!(
                CsvInput::new(input.as_bytes()),
                Err(CsvError::InvalidHeader { .. })
            ),
            "{input:?}"
        );
    }
    assert!(
        CsvInput::new(&b"type,client,tx,amount\n"[..])
            .unwrap()
            .next()
            .is_none()
    );
}

#[test]
fn rejects_invalid_record_shapes_and_types_at_the_record_line() {
    for (row, unknown_type) in [
        ("deposit,1,7", false),
        ("withdrawal,1,7", false),
        ("deposit,1,7,1,extra", false),
        ("dispute,1,7,,extra", false),
        ("dispute,1", false),
        ("unknown,1,7,1", true),
    ] {
        let input = format!("type,client,tx,amount\n{row}\n");
        let error = CsvInput::new(input.as_bytes())
            .unwrap()
            .next()
            .unwrap()
            .unwrap_err();
        assert!(error.to_string().contains("line 2"), "{error}");
        match error {
            CsvError::InvalidRecord { line: Some(2), .. } if !unknown_type => {}
            CsvError::UnknownType { line: Some(2), .. } if unknown_type => {}
            other => panic!("unexpected error for {row}: {other:?}"),
        }
    }
}

#[test]
fn retains_identifier_and_amount_errors_with_column_and_line_context() {
    for row in [
        "deposit,-1,7,1",
        "deposit,65536,7,1",
        "deposit,x,7,1",
        "deposit,1,4294967296,1",
        "deposit,1,-1,1",
        "dispute,1,,",
    ] {
        let input = format!("type,client,tx,amount\n{row}\n");
        let error = CsvInput::new(input.as_bytes())
            .unwrap()
            .next()
            .unwrap()
            .unwrap_err();
        assert!(
            matches!(
                error,
                CsvError::InvalidId {
                    line: Some(2),
                    column: "client" | "tx",
                    ..
                }
            ),
            "{row}: {error:?}"
        );
        assert!(error.source().unwrap().is::<csv::Error>());
    }
    for amount in [
        "",
        " ",
        "0",
        "-1",
        "1.00001",
        "1.00000",
        "invalid",
        "79228162514264337593543950335",
        "792281625142643375935439503350",
    ] {
        let input = format!("type,client,tx,amount\nwithdrawal,1,7,{amount}\n");
        let error = CsvInput::new(input.as_bytes())
            .unwrap()
            .next()
            .unwrap()
            .unwrap_err();
        assert!(
            matches!(error, CsvError::InvalidAmount { line: Some(2), .. }),
            "{amount}: {error:?}"
        );
        assert!(error.source().unwrap().is::<DomainError>());
    }
}

#[test]
fn yields_the_first_command_before_a_later_fatal_record() {
    let input = b"type,client,tx,amount\ndeposit,1,7,1\nwithdrawal,1,8,invalid\ndeposit,1,9,1\n";
    let mut commands = CsvInput::new(&input[..]).unwrap();
    assert!(matches!(commands.next(), Some(Ok(Command::Deposit { .. }))));
    assert!(matches!(
        commands.next(),
        Some(Err(CsvError::InvalidAmount { line: Some(3), .. }))
    ));
    assert!(commands.next().is_none());
}

struct FailingReader {
    remaining: &'static [u8],
}
impl Read for FailingReader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if self.remaining.is_empty() {
            return Err(io::Error::other("injected read failure"));
        }
        self.remaining.read(output)
    }
}

#[test]
fn preserves_reader_io_errors_after_a_valid_command() {
    let reader = FailingReader {
        remaining: b"type,client,tx,amount\ndeposit,1,7,1\n",
    };
    let mut commands = CsvInput::new(reader).unwrap();
    assert!(commands.next().unwrap().is_ok());
    let error = commands.next().unwrap().unwrap_err();
    assert!(matches!(&error, CsvError::Csv(source) if source.is_io_error()));
    assert!(error.source().unwrap().is::<csv::Error>());
}

#[test]
fn writes_exact_header_signed_balances_and_lock_state_in_supplied_order() {
    let accounts = [
        Account {
            client: ClientId(2),
            available: -Amount::parse("2.5").unwrap().value(),
            held: Amount::parse("3.75").unwrap().value(),
            status: AccountStatus::Locked,
        },
        Account::new(ClientId(1)),
    ];
    let mut output = Vec::new();
    write_accounts(&mut output, &accounts).unwrap();
    assert_eq!(
        String::from_utf8(output).unwrap(),
        "client,available,held,total,locked\n2,-2.5000,3.7500,1.2500,true\n1,0.0000,0.0000,0.0000,false\n"
    );
    let mut empty = Vec::new();
    write_accounts(&mut empty, &[]).unwrap();
    assert_eq!(empty, b"client,available,held,total,locked\n");
}

struct FailingWriter {
    fail_flush: bool,
}
impl Write for FailingWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if self.fail_flush {
            Ok(buffer.len())
        } else {
            Err(io::Error::other("injected write failure"))
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("injected flush failure"))
    }
}

#[test]
fn propagates_write_and_flush_errors() {
    for fail_flush in [false, true] {
        let error = write_accounts(FailingWriter { fail_flush }, &[]).unwrap_err();
        assert!(error.source().is_some());
        assert!(error.to_string().contains(if fail_flush {
            "injected flush failure"
        } else {
            "injected write failure"
        }));
    }
}

#[test]
fn preserves_the_checked_total_error() {
    let account = Account {
        client: ClientId(1),
        available: Amount::parse("7922816251426433759354395.0335")
            .unwrap()
            .value(),
        held: Amount::parse("0.0001").unwrap().value(),
        status: AccountStatus::Active,
    };
    let error = write_accounts(Vec::new(), &[account]).unwrap_err();
    assert!(matches!(&error, CsvError::InvalidBalance { client: 1, .. }));
    assert!(error.source().unwrap().is::<DomainError>());
}
