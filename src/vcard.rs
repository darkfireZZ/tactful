use {
    crate::{Contact, PhoneNumberType},
    anyhow::Context,
    ical_vcard::Contentline,
    std::{io::Write, iter::IntoIterator},
};

pub fn contacts_to_vcard<'a, C, W>(writer: W, contacts: C) -> anyhow::Result<()>
where
    C: IntoIterator<Item = &'a Contact>,
    W: Write,
{
    let mut writer = ical_vcard::Writer::new(writer);
    for contact in contacts {
        writer
            .write_all(
                contact_to_contentlines(contact)
                    .context("Contact could not be serialized to vCard")?,
            )
            .context("Failed to write contacts to vCard")?;
    }
    Ok(())
}

fn contact_to_contentlines(contact: &Contact) -> anyhow::Result<Vec<Contentline>> {
    let mut contentlines = vec![
        Contentline::new("BEGIN", "VCARD"),
        Contentline::new("VERSION", "4.0"),
        Contentline::try_new(
            "FN",
            format!("{} {}", &contact.name.first, &contact.name.last),
        )
        .context("Failed to write name to contentline because it contains control characters")?,
        Contentline::try_new(
            "N",
            format!("{};{};;;", &contact.name.last, &contact.name.first),
        )
        .context("Failed to write name to contentline because it contains control characters")?,
    ];

    for phone_number in &contact.phone_numbers {
        let type_param = match phone_number.ty {
            PhoneNumberType::Mobile => "cell",
            PhoneNumberType::Home => "home",
            PhoneNumberType::Work => "work",
        };
        let formatted_number = phone_number
            .number
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>();
        contentlines.push(
            Contentline::new("TEL", format!("tel:{formatted_number}"))
                .add_param("VALUE", ["uri"])
                .add_param("TYPE", [type_param]),
        );
    }

    for email_address in &contact.email_addresses {
        contentlines.push(
            Contentline::try_new("EMAIL", email_address)
                .context("Failed to write email address to contentline")?,
        );
    }

    if let Some(address) = &contact.address {
        contentlines.push(
            Contentline::try_new(
                "ADR",
                format!(
                    ";;{street} {number};{locality};;{postal_code};{country}",
                    street = address.street,
                    number = address.number,
                    locality = address.locality,
                    postal_code = address.postal_code,
                    country = address.country.name
                ),
            )
            .context("Failed to write address to contentline")?,
        );
    }

    if let Some(birthday) = &contact.birthday {
        let birthday = birthday
            .to_vcard_string_repr()
            .context("Failed to write birthday to contentline")?;
        contentlines.push(Contentline::new("BDAY", birthday));
    }

    contentlines.push(Contentline::new("END", "VCARD"));

    Ok(contentlines)
}
