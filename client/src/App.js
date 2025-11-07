import React, { useState } from "react";

function App() {
  const backendUrl = "http://127.0.0.1:8081";
  const [fileType, setFileType] = useState("csv");

  const downloadUrl =
    fileType === "csv"
      ? `${backendUrl}/download/csv`
      : fileType === "excel"
      ? `${backendUrl}/download/excel`
      : `${backendUrl}/download/pdf`;

  // Minimalist card-style container
  const containerStyle = {
    display: "flex",
    flexDirection: "column",
    alignItems: "center",
    justifyContent: "center",
    height: "100vh",
    backgroundColor: "#f5f5f5",
    fontFamily: "'Helvetica Neue', Helvetica, Arial, sans-serif",
  };

  const cardStyle = {
    backgroundColor: "#ffffff",
    padding: "40px 60px",
    borderRadius: "15px",
    boxShadow: "0 10px 25px rgba(0, 0, 0, 0.1)",
    textAlign: "center",
    minWidth: "350px",
  };

  const selectStyle = {
    padding: "12px 15px",
    marginRight: "15px",
    borderRadius: "8px",
    border: "1px solid #ccc",
    fontSize: "16px",
    outline: "none",
    backgroundColor: "#fafafa",
    transition: "0.3s",
  };

  const buttonStyle = {
    padding: "12px 25px",
    borderRadius: "8px",
    border: "none",
    backgroundColor: "#007bff",
    color: "#fff",
    fontSize: "16px",
    fontWeight: "bold",
    cursor: "pointer",
    transition: "0.3s",
  };

  const buttonHoverStyle = {
    backgroundColor: "#0056b3",
  };

  const [hover, setHover] = useState(false);

  return (
    <div style={containerStyle}>
      <div style={cardStyle}>
        <h1 style={{ marginBottom: "25px", color: "#333" }}>Download Student Data</h1>

        <select
          value={fileType}
          onChange={(e) => setFileType(e.target.value)}
          style={selectStyle}
        >
          <option value="csv">CSV</option>
          <option value="excel">Excel</option>
          <option value="pdf">PDF</option>
        </select>

        <a
          href={downloadUrl}
          download={
            fileType === "csv"
              ? "students.csv"
              : fileType === "excel"
              ? "students.xlsx"
              : "students.pdf"
          }
        >
          <button
            style={{ ...buttonStyle, ...(hover ? buttonHoverStyle : {}) }}
            onMouseEnter={() => setHover(true)}
            onMouseLeave={() => setHover(false)}
          >
            Download
          </button>
        </a>
      </div>
    </div>
  );
}

export default App;
