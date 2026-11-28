struct Sale {
    month: &'static str,
    revenue: f64,
    products: u32,
}

impl Sale {
    fn revenue_per_product(&self) -> f64 {
        self.revenue / self.products as f64
    }
}

fn percentage_change(old: f64, new: f64) -> f64 {
    (new - old) / old * 100.0
}

fn main() {
    let sales = [
        Sale {
            month: "January",
            revenue: 80_000.0,
            products: 400,
        },
        Sale {
            month: "February",
            revenue: 85_000.0,
            products: 420,
        },
        Sale {
            month: "March",
            revenue: 82_000.0,
            products: 410,
        },
        Sale {
            month: "April",
            revenue: 95_000.0,
            products: 450,
        },
        Sale {
            month: "May",
            revenue: 110_000.0,
            products: 500,
        },
        Sale {
            month: "June",
            revenue: 130_000.0,
            products: 550,
        },
    ];

    let january = &sales[0];
    let february = &sales[1];
    let march = &sales[2];
    let june = &sales[5];

    // Part A: Data Analysis

    println!("\nPART A: DATA ANALYSIS");
    println!("----------------------------------------");

    let total: f64 = sales.iter().map(|s| s.revenue).sum();
    let average = total / sales.len() as f64;
    let products: u32 = sales.iter().map(|s| s.products).sum();

    let highest = sales
        .iter()
        .max_by(|a, b| a.revenue.total_cmp(&b.revenue))
        .unwrap();

    let lowest = sales
        .iter()
        .min_by(|a, b| a.revenue.total_cmp(&b.revenue))
        .unwrap();

    println!("Total revenue: NZ${:.2}", total);
    println!("Average monthly revenue: NZ${:.2}", average);
    println!(
        "Highest revenue: {} (NZ${:.2})",
        highest.month, highest.revenue
    );
    println!(
        "Lowest revenue: {} (NZ${:.2})",
        lowest.month, lowest.revenue
    );
    println!("Total products sold: {}", products);

    println!("\nAverage revenue per product:");

    for sale in &sales {
        println!("{:<12} NZ${:.2}", sale.month, sale.revenue_per_product());
    }

    println!(
        "\nJanuary to June revenue growth: {:.2}%",
        percentage_change(january.revenue, june.revenue)
    );

    // Part B: Identifying Trends

    println!("\nPART B: IDENTIFYING TRENDS");
    println!("----------------------------------------");

    let consistent = sales.windows(2).all(|s| s[1].revenue > s[0].revenue);

    println!("Consistent monthly growth: {}", consistent);

    for pair in sales.windows(2) {
        if pair[1].revenue < pair[0].revenue {
            println!("Revenue declined in {}", pair[1].month);
        }
    }

    println!(
        "February to March change: NZ${:.2} ({:.2}%)",
        march.revenue - february.revenue,
        percentage_change(february.revenue, march.revenue)
    );

    println!(
        "Products sold increased: {}",
        june.products > january.products
    );

    println!(
        "Sales volume growth: {:.2}%",
        percentage_change(january.products as f64, june.products as f64)
    );

    println!(
        "Revenue per product increased: {}",
        june.revenue_per_product() > january.revenue_per_product()
    );

    println!(
        "Revenue per product growth: {:.2}%",
        percentage_change(january.revenue_per_product(), june.revenue_per_product())
    );

    // Part C: Business Interpretation

    // Key findings:
    // 1. Revenue increased by 62.50% from January to June.
    // 2. March was the only month with declining revenue,
    //    decreasing by NZ$3,000 (3.53%).
    // 3. Sales volume increased by 37.50%, while average
    //    revenue per product increased by 18.18%.

    // Interpretation:
    // Revenue growth was associated with both increasing sales
    // volume and increasing average revenue per product,
    // with sales volume showing greater proportional growth.

    // Recommendations:
    // 1. Investigate the factors contributing to the March decline.
    // 2. Optimise inventory, pricing and marketing for high-performing
    //    products to support continued revenue growth.
}
